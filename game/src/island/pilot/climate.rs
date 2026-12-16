//! Weather and graphics controls in the same coordinate system as the swim dock.
use super::*;
use crate::island::weather::{CLOCKS, DAYS, HOURS, LIGHTNING, NAMES};
const WHITE: u32 = 0xe9f8fd;
const MINT: u32 = 0x93f4db;
const MUTED: u32 = 0xa1becd;
#[derive(Clone, Copy)]
pub(super) enum Set {
    Mode(u8),
    Time(u8),
    Clock(u8),
    Lock,
    Flash,
    Power(i8),
    Wind(i8),
    Day(i8),
    Offset(i8),
}
impl Pilot {
    pub(super) fn change_weather(&mut self, which: Set) {
        use Set::*;
        let sky = &mut self.cam.sky;
        if !sky.active() {
            return;
        }
        let add = |v: u8, d: i8, max: u8| v.saturating_add_signed(d).min(max);
        if !matches!(which, Lock | Flash) {
            sky.locked = false;
        }
        match which {
            Mode(i) => sky.mode = i,
            Time(i) => {
                sky.hour = HOURS[i as usize];
                sky.clock = 0;
            }
            Clock(i) => {
                sky.clock = i;
                if i == 2 {
                    sky.hour = crate::sys::local_hour();
                }
            }
            Lock => sky.locked = !sky.locked,
            Flash => sky.flashes = (sky.flashes + 1) % 3,
            Power(d) => sky.intensity = add(sky.intensity, d, 10),
            Wind(d) => sky.wind_scale = add(sky.wind_scale, d, 10),
            Day(d) => {
                sky.day_length = add(sky.day_length, d, (DAYS.len() - 1) as u8);
                sky.clock = 1;
            }
            Offset(d) => {
                sky.hour = (sky.hour + 0.25 * d as f32).rem_euclid(24.);
                sky.clock = 0;
            }
        }
        weather::advance(&mut self.cam, self.book.current.spec, 0., 0., false);
        self.remember();
    }
}
pub(super) fn covered(w: &Window) -> bool {
    #[cfg(windows)]
    {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(h) = w.window_handle() {
            if let RawWindowHandle::Win32(v) = h.as_raw() {
                return crate::sys::wallpaper::window_covered(v.hwnd.get() as _);
            }
        }
    }
    false
}
pub(super) fn draw(ui: &mut Controls, w: f32, h: f32, c: Camera) {
    let s = c.sky;
    let (x, y) = ((w - 778.) / 2., (h - 434.) / 2.);
    ui.panel(x, y, 778., 434.);
    ui.label(x + 22., y + 15., 23., true, WHITE, "Weather");
    ui.label(
        x + 148.,
        y + 23.,
        14.,
        true,
        MINT,
        &format!(
            "{}     {}     Rain {:.0}%     Wind {:.0}%     Shelter {:.0}%",
            s.time(),
            NAMES[s.mode as usize],
            s.local_rain * 100.,
            s.wind * 100.,
            s.shelter * 100.
        ),
    );
    ui.button(
        x + 653.,
        y + 13.,
        104.,
        34.,
        "Close   Esc",
        Action::Panel(Menu::Climate),
        false,
    );
    for (i, label) in NAMES.iter().enumerate() {
        ui.button(
            x + 21. + i as f32 * 148.,
            y + 61.,
            143.,
            36.,
            label,
            Action::Change(Set::Mode(i as u8)),
            s.mode == i as u8,
        );
    }
    for (i, (label, value, dec, inc)) in [
        (
            "Intensity",
            format!("{}%", s.intensity * 10),
            Set::Power(-1),
            Set::Power(1),
        ),
        (
            "Wind",
            format!("{}%", s.wind_scale * 10),
            Set::Wind(-1),
            Set::Wind(1),
        ),
        (
            "Day length",
            format!("{} min", DAYS[s.day_length as usize]),
            Set::Day(-1),
            Set::Day(1),
        ),
        ("Time", s.time(), Set::Offset(-1), Set::Offset(1)),
    ]
    .into_iter()
    .enumerate()
    {
        let left = x + 22. + 379. * (i % 2) as f32;
        let v = y + 112. + 46. * (i / 2) as f32;
        ui.label(left, v + 8., 15., true, WHITE, label);
        ui.button(left + 154., v, 40., 34., "−", Action::Change(dec), false);
        ui.label(left + 214., v + 8., 15., true, MINT, &value);
        ui.button(left + 312., v, 40., 34., "+", Action::Change(inc), false);
    }
    for (i, label) in CLOCKS.iter().enumerate() {
        ui.button(
            x + 21. + i as f32 * 128.,
            y + 209.,
            123.,
            34.,
            label,
            Action::Change(Set::Clock(i as u8)),
            s.clock == i as u8,
        );
    }
    ui.button(
        x + 410.,
        y + 209.,
        347.,
        34.,
        if s.locked {
            "Time and forecast locked"
        } else {
            "Lock time and forecast"
        },
        Action::Change(Set::Lock),
        s.locked,
    );
    for (i, label) in ["Dawn", "Morning", "Day", "Sunset", "Dusk", "Night"]
        .iter()
        .enumerate()
    {
        ui.button(
            x + 21. + i as f32 * 123.5,
            y + 255.,
            119.,
            34.,
            label,
            Action::Change(Set::Time(i as u8)),
            s.clock == 0 && (HOURS[i] - s.hour).abs() < 0.001,
        );
    }
    ui.label(x + 22., y + 319., 15., true, WHITE, "Lightning");
    ui.button(
        x + 114.,
        y + 310.,
        122.,
        35.,
        LIGHTNING[s.flashes as usize],
        Action::Change(Set::Flash),
        s.flashes == 2,
    );
    ui.label(x + 262., y + 319., 15., true, WHITE, "Sound");
    ui.button(
        x + 331.,
        y + 310.,
        102.,
        35.,
        if surface::enabled() { "On" } else { "Off" },
        Action::Water(2),
        surface::enabled(),
    );
    ui.label(x + 462., y + 319., 15., true, WHITE, "Camera");
    ui.button(
        x + 552.,
        y + 310.,
        205.,
        35.,
        ["Full swell", "Gentle", "Steady"][surface::mode() as usize],
        Action::Water(0),
        false,
    );
    ui.label(
        x + 22.,
        y + 366.,
        14.,
        false,
        MUTED,
        "Auto moves showers with the wind. Cycle advances daylight. Local follows your PC clock.",
    );
    ui.label(
        x + 22.,
        y + 393.,
        14.,
        false,
        MUTED,
        "Lock holds the sky as you swim. Save the world to return to these conditions.",
    );
}
pub(super) fn graphics(ui: &mut Controls, w: f32, h: f32) {
    let (x, y) = ((w - 680.) / 2., (h - 318.) / 2.);
    ui.panel(x, y, 680., 318.);
    ui.label(x + 23., y + 20., 24., true, WHITE, "Graphics");
    ui.button(
        x + 555.,
        y + 16.,
        104.,
        34.,
        "Close   Esc",
        Action::Panel(Menu::Graphics),
        false,
    );
    for (i, (name, details, bit)) in [
        (
            "Ray tracing",
            "DirectX ray tracing for the underwater scene.",
            1,
        ),
        (
            "DLSS Super Resolution",
            "Reconstruct detail from a lower render resolution.",
            2,
        ),
        (
            "Motion interpolation",
            "Insert a frame between consecutive views.",
            4,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let top = y + 74. + 67. * i as f32;
        let on = render::fx::flags() & bit != 0;
        let available = render::fx::available() & bit != 0;
        ui.label(x + 24., top, 17., true, WHITE, name);
        ui.label(x + 24., top + 24., 14., false, MUTED, details);
        ui.button(
            x + 504.,
            top,
            154.,
            39.,
            if !available {
                "Unavailable"
            } else if on {
                "On"
            } else {
                "Off"
            },
            Action::Fx(bit),
            on && available,
        );
    }
    ui.label(
        x + 24.,
        y + 275.,
        14.,
        false,
        MINT,
        "These settings depend on the active graphics device and runtime.",
    );
}

pub(in crate::island) fn weather_check(r: &mut Render, out: &wgpu::Texture) -> Result<(), String> {
    use std::path::Path;
    let spec = world::active();
    let whale = discoveries::all()
        .iter()
        .find(|s| s.key == 5)
        .copied()
        .ok_or("Whale fall missing")?;
    let mut pilot = Pilot::new();
    let mut c = spec.start(0);
    c.float = true;
    c.yaw = 0.;
    c.pitch = 0.055;
    weather::scene(&mut c, spec, 1, 13.5, 2.);
    c.bob();
    let surface = c;
    for i in 0..16 {
        let mut c = surface;
        let mut age = 7.;
        let mut hour = 13.5;
        let mode = match i {
            0 => {
                hour = 6.23;
                1
            }
            1 => 1,
            2 => {
                hour = 17.75;
                1
            }
            3 => {
                hour = 22.;
                1
            }
            4 => 2,
            5 => 3,
            6 | 7 => 4,
            8 => {
                c = spec.start(0);
                4
            }
            9 => {
                c = spec.start(5);
                4
            }
            10 => {
                c = whale.camera();
                4
            }
            11 => {
                age = spec.period() * 0.39;
                c.yaw = 2.9;
                c.pitch = 0.09;
                0
            }
            12 => {
                c = spec.start(2);
                4
            }
            _ => {
                c = spec.start(0);
                0
            }
        };
        if i == 7 {
            age = 0.16;
        }
        c.t += age;
        weather::scene(&mut c, spec, mode, hour, age);
        if i == 0 || i == 2 || i == 3 {
            let orb = c.sky.sun();
            c.yaw = orb.x.atan2(-orb.z);
            c.pitch = if i == 3 { 0.62 } else { 0.075 };
        }
        if i == 7 {
            c.sky.flashes = 2;
            weather::advance(&mut c, spec, 0., 0., false);
        }
        c.motion = Default::default();
        c.bob();
        r.ensure(c)?;
        if !world::can_swim(c, &r.blocks) {
            return Err(format!("Weather view {i} blocked at {:?}", c.eye));
        }
        pilot.cam = c;
        pilot.menu = match i {
            13 => Menu::Climate,
            14 => Menu::Graphics,
            _ => Menu::None,
        };
        let hud = i >= 13;
        if hud {
            pilot.draw(&mut r.painter, out.width() as f32, out.height() as f32);
        }
        r.history_reset();
        let cmd = r.draw(c, &gfx::view(out), hud);
        let pixels = crate::island::review::readback(&r.gpu, cmd, out);
        r.check()?;
        gfx::renderer::save_png(
            Path::new(&format!("view{i:02}.png")),
            out.width(),
            out.height(),
            &pixels,
        )?;
        eprintln!(
            "Weather {i}  {}  {}  rain {:.2}  swell {:.2}  shelter {:.2}",
            NAMES[mode as usize],
            c.sky.time(),
            c.sky.local_rain,
            c.rain,
            c.sky.shelter
        );
    }
    // Let the real forecast advance through the passage of a rain band.
    // Hold at sea, then clear the sky and verify the sea settles more slowly.
    let mut at_sea = surface;
    weather::scene(&mut at_sea, spec, 0, 13.5, 0.);
    at_sea.sky.clock = 1;
    let mut wet = 0.0f32;
    let mut dry = 1.0f32;
    for _ in 0..(spec.period() * 25.).ceil() as u32 {
        at_sea.t += 0.1;
        weather::advance(&mut at_sea, spec, 0.1, 0., false);
        wet = wet.max(at_sea.sky.local_rain);
        dry = dry.min(at_sea.sky.local_rain);
    }
    if wet - dry < 0.35 || at_sea.sky.hour == 13.5 {
        return Err(format!(
            "Stationary forecast failed to change, rain {dry}–{wet}"
        ));
    }
    weather::scene(&mut at_sea, spec, 4, 17.75, 20.);
    at_sea.sky.locked = true;
    at_sea.sky.clock = 1;
    let held = at_sea.sky;
    for _ in 0..150 {
        at_sea.t += 0.1;
        weather::advance(&mut at_sea, spec, 0.1, 0., false);
    }
    let sky = at_sea.sky;
    if held.age != sky.age || held.hour != sky.hour || held.travel != sky.travel {
        return Err("The forecast lock advanced while the swimmer was active".into());
    }
    at_sea.sky.locked = false;
    at_sea.sky.mode = 1;
    for _ in 0..100 {
        at_sea.t += 0.1;
        weather::advance(&mut at_sea, spec, 0.1, 0., false);
    }
    if at_sea.sky.age == held.age || at_sea.sky.local_rain > 0.02 || at_sea.rain < 0.2 {
        return Err("Storm did not leave a trailing swell".into());
    }
    eprintln!("Passing shower range {dry:.2}–{wet:.2}, locked sky held 15 s, residual swell {:.2} after 10 s of clearing", at_sea.rain);
    for mut start in [surface, spec.start(5), whale.camera()] {
        r.ensure(start)?;
        weather::scene(&mut start, spec, 1, 17.2, 15.);
        start.sky.mode = 4;
        start.sky.clock = 1;
        pilot.cam = start;
        pilot.vel = Vec3::ZERO;
        pilot.menu = Menu::None;
        pilot.paused = false;
        for _ in 0..56 {
            pilot.tick(1. / 30., &r.blocks);
        }
        let old = pilot.cam;
        let snapshot = library::roundtrip(&pilot.book.current)?;
        pilot.paused = true;
        pilot.vel = Vec3::ZERO;
        for _ in 0..300 {
            pilot.tick(0.1, &r.blocks);
        }
        if pilot.cam.eye != old.eye
            || pilot.cam.t != old.t
            || pilot.cam.sky != old.sky
            || pilot.cam.sky != snapshot.cam.sky
        {
            return Err("Weather changed during hold or save".into());
        }
        pilot.paused = false;
        pilot.cam = snapshot.cam;
        let mut reference = old;
        for f in 0..120 {
            let dt = 1. / 30.;
            reference.t += dt;
            reference.eye = pilot.cam.eye;
            weather::advance(&mut reference, spec, dt, 0., false);
            let before = pilot.cam;
            pilot.tick(dt, &r.blocks);
            let after = pilot.cam;
            if after.sky != reference.sky
                || after.eye.distance(before.eye) > 0.16
                || !world::can_swim(after, &r.blocks)
            {
                return Err(format!("Resume drift at {:?}, frame {f}", after.eye));
            }
            if f % 15 == 0 {
                let cmd = r.draw(after, &gfx::view(out), false);
                r.gpu.queue.submit(Some(cmd.finish()));
                r.check()?;
            }
        }
        eprintln!(
            "Storm round trip, held 30s and resumed 120 simulation steps at {:?}",
            start.eye
        );
    }
    Ok(())
}
