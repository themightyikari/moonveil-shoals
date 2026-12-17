//! Forecast, wind and light all use the same per-world simulation clock.
//! No render time, OS timestamp or machine telemetry can alter the geography.
use super::*;
use serde_json::{json, Value};
use std::f32::consts::TAU;

pub const NAMES: [&str; 5] = ["Auto", "Clear", "Mist", "Rain", "Storm"];
pub const CLOCKS: [&str; 3] = ["Fixed", "Cycle", "Local"];
pub const LIGHTNING: [&str; 3] = ["Off", "Reduced", "Full"];
pub const DAYS: [u16; 6] = [5, 10, 20, 45, 90, 180];
pub const HOURS: [f32; 6] = [6.23, 9., 13.5, 17.75, 18.48, 22.];
const DEFAULT_HOUR: f32 = 13.5;
fn ramp(a: f32, b: f32, v: f32) -> f32 {
    let x = ((v - a) / (b - a)).clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn hash(seed: u64, k: u64) -> f32 {
    (world::key(seed, world::WEATHER, 1, 0, k) >> 40) as f32 / 16777216.
}
fn local_change(now: f32, target: f32, dt: f32) -> f32 {
    let distance = (target - now + 12.).rem_euclid(24.) - 12.;
    now + distance.clamp(-dt * 0.18, dt * 0.18)
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Sky {
    enabled: bool,
    pub mode: u8,
    pub clock: u8,
    pub flashes: u8,
    pub locked: bool,
    pub hour: f32,
    pub day_length: u8,
    pub intensity: u8,
    pub wind_scale: u8,
    // Clock position and front position are independent. The wind knob
    // changes the speed of an existing storm rather than moving its origin.
    pub age: f32,
    pub travel: f32,
    direction: f32,
    pub wind: f32,
    pub shelter: f32,
    pub rain: f32,
    pub clouds: f32,
    pub mist: f32,
    pub storm: f32,
    mask: f32,
    pub local_rain: f32,
    shade: f32,
    pub flash: f32,
    pub thunder: f32,
}
impl Sky {
    pub fn active(self) -> bool {
        self.enabled
    }
    fn sun_vector(self) -> Vec3 {
        let (s, c) = ((self.hour - 6.) * TAU / 24.).sin_cos();
        vec3(-c, s, 0.34 + 0.18 * c).normalize()
    }
    pub fn sun(self) -> Vec3 {
        let d = self.sun_vector();
        if d.y < 0. {
            -d
        } else {
            d
        }
    }
    pub fn uniform(self) -> [[f32; 4]; 4] {
        let (y, x) = self.direction.sin_cos();
        [
            [x, y, self.wind, self.travel],
            [self.rain, self.clouds, self.mist, self.storm],
            [
                self.hour,
                self.sun_vector().y,
                self.flash,
                if self.enabled { 1. } else { 0. },
            ],
            [self.local_rain, self.shade, self.shelter, self.mask],
        ]
    }
    pub fn time(self) -> String {
        let m = ((self.hour * 60.).floor() as u32) % 1440;
        format!("{:02}:{:02}", m / 60, m % 60)
    }
    pub fn encode(self) -> Value {
        json!({
            "mode":self.mode,"clock":self.clock,"flashes":self.flashes,"locked":self.locked,
            "hour":self.hour,"day_length":self.day_length,"intensity":self.intensity,
            "wind_scale":self.wind_scale,"age":self.age,"travel":self.travel,
            "heading":self.direction,"wind":self.wind,"shelter":self.shelter,"rain":self.rain,
            "clouds":self.clouds,"mist":self.mist,"storm":self.storm,"regional":self.mask,
            "local":self.local_rain,"shade":self.shade,"flash":self.flash,"thunder":self.thunder
        })
    }
    pub fn decode(v: &Value) -> Option<Self> {
        if v.is_null() {
            return Some(Self::default());
        }
        let amount = |key: &str, upper: f32| -> Option<f32> {
            let f = v[key].as_f64()? as f32;
            (f >= 0. && f <= upper).then_some(f)
        };
        let sel = |key: &str, n: u8| -> Option<u8> {
            let k = u8::try_from(v[key].as_u64()?).ok()?;
            (k < n).then_some(k)
        };
        Some(Self {
            enabled: true,
            mode: sel("mode", 5)?,
            clock: sel("clock", 3)?,
            flashes: sel("flashes", 3)?,
            locked: v["locked"].as_bool()?,
            hour: amount("hour", 24.)?,
            day_length: sel("day_length", DAYS.len() as u8)?,
            intensity: sel("intensity", 11)?,
            wind_scale: sel("wind_scale", 11)?,
            age: amount("age", 1e8)?,
            travel: amount("travel", 1e9)?,
            direction: amount("heading", TAU)?,
            wind: amount("wind", 1.)?,
            shelter: amount("shelter", 1.)?,
            rain: amount("rain", 1.)?,
            clouds: amount("clouds", 1.)?,
            mist: amount("mist", 1.)?,
            storm: amount("storm", 1.)?,
            mask: amount("regional", 1.)?,
            local_rain: amount("local", 1.)?,
            shade: amount("shade", 1.)?,
            flash: amount("flash", 1.)?,
            thunder: amount("thunder", 1.)?,
        })
    }
    pub(super) fn new(spec: world::Spec) -> Self {
        let seed = spec.seed;
        Self {
            enabled: true,
            hour: DEFAULT_HOUR,
            day_length: 2,
            clock: 1,
            intensity: 10,
            wind_scale: 8,
            direction: (0.02 + 0.96 * hash(seed, 5)) * TAU,
            travel: 121. + hash(seed, 6) * 189.,
            ..Self::default()
        }
    }
    // Smooth, curved rain bands repeat well outside the view cone. The field is
    // sampled identically by the surface, sea floor and rain audio.
    fn local(self, p: Vec3) -> (f32, f32) {
        let (y, x) = self.direction.sin_cos();
        let side = -y * p.x + x * p.z;
        let u = p.x * x + p.z * y - self.travel;
        let across = u + 18. * (side * 0.023).sin() + 6. * (side * 0.063).sin();
        let distance = (across + 240.).rem_euclid(480.) - 240.;
        let rain = self.rain * (1. - self.mask * ramp(36., 112., distance.abs()));
        let shade = (self.clouds * (0.74 + 0.26 * (u * 0.034 + (side * 0.025).sin()).cos())
            + rain * 0.26)
            .clamp(0., 1.);
        (rain, shade)
    }
    fn target(self, spec: world::Spec) -> [f32; 5] {
        let cycle = self.age / spec.period();
        let degree = hash(spec.seed, 11 + (cycle.floor() as u64) % 8192);
        let pulse = ramp(0.06, 0.28, cycle.fract()) * (1. - ramp(0.67, 0.96, cycle.fract()));
        let [rain, cloud, mist, storm, wind] = match self.mode {
            1 => [0., 0.11, 0., 0., 0.24],
            2 => [0., 0.53, 0.94, 0., 0.12],
            3 => [0.81, 0.8, 0.19, 0.06, 0.63],
            4 => [1., 0.99, 0.38, 1., 1.],
            _ => [
                0.25 + pulse * (0.48 + degree * 0.27),
                0.17 + pulse * (0.50 + degree * 0.32),
                0.022 + pulse * (0.32 - 0.19 * degree),
                pulse * ramp(0.36, 0.93, degree),
                0.34 + pulse * (0.30 + degree * 0.35),
            ],
        };
        let mix = self.intensity as f32 * 0.1;
        [
            rain * mix,
            0.07 + mix * (cloud - 0.07),
            mist * mix,
            storm * mix,
            (wind * self.wind_scale as f32 * 0.125).min(1.),
        ]
    }
    pub fn lightning_period(self, spec: world::Spec) -> f32 {
        14. + hash(spec.seed, 31) * 10.
    }
    fn cues(&mut self, spec: world::Spec) {
        let age = self.age.rem_euclid(self.lightning_period(spec));
        let strength = self.storm * (0.25 + 0.75 * self.local_rain);
        // Opt-in, single soft flash at long intervals. Reduced mode is
        // diffuse, longer and much dimmer. Never hold a flash with Lock.
        self.flash = if self.locked {
            0.
        } else {
            strength
                * match self.flashes {
                    2 => ramp(0., 0.105, age) * (1. - ramp(0.105, 0.94, age)),
                    1 => 0.16 * ramp(0., 0.52, age) * (1. - ramp(0.52, 1.93, age)),
                    _ => 0.,
                }
        };
        let lag = 1.77 + hash(spec.seed, 23) * 1.9;
        self.thunder = if self.locked {
            0.
        } else {
            strength * ramp(lag, lag + 0.33, age) * (1. - ramp(lag + 0.33, lag + 4.75, age))
        };
    }
}

// Integrate the upwind shelter of a lee shore over three diverging rays.
// This samples the seeded terrain directly, independent of tile residency.
fn windbreak(spec: world::Spec, eye: Vec3, angle: f32) -> f32 {
    let mut blocked = 0.;
    for da in [-0.32, 0., 0.32] {
        let (y, x) = (angle + da).sin_cos();
        let mut ray = 0.0f32;
        for d in [6., 12., 21., 32., 48., 66., 89., 116., 152., 195.] {
            let alt = terrain::preview(
                spec.seed,
                spec.generator,
                spec.relief,
                eye.x - d * x,
                eye.z - d * y,
            );
            ray = ray.max(ramp(-2.2, 2.1, alt) * (1. - ramp(26., 231., d) * 0.85));
        }
        blocked += ray / 3.;
    }
    (0.79 * blocked + 0.21 * habitat::sample(eye).shelter).clamp(0., 1.)
}
pub fn scene(c: &mut Camera, spec: world::Spec, mode: u8, hour: f32, age: f32) {
    let mut sky = Sky::new(spec);
    sky.hour = hour.rem_euclid(24.);
    sky.mode = mode.min(4);
    sky.age = age.max(0.);
    if sky.mode == 0 {
        sky.mask = 1.;
    }
    sky.travel += (4.7 + 1.4 * hash(spec.seed, 19)) * sky.age;
    c.sky = sky;
    advance(c, spec, 0., 0., true);
}
pub fn restore(c: &mut Camera, spec: world::Spec, rain: usize, age: f32) {
    if spec.generator >= 5 && !c.sky.active() {
        let hour = if c.day < 0.12 {
            22.
        } else if c.day < 0.65 {
            17.75
        } else {
            DEFAULT_HOUR
        };
        scene(c, spec, [0, 3, 1][rain.min(2)], hour, age);
    }
}
pub fn advance(c: &mut Camera, spec: world::Spec, dt: f32, load: f32, seeded: bool) {
    let sky = &mut c.sky;
    if !sky.enabled {
        return;
    }
    let dt = dt.clamp(0., 0.1);
    let blend = |tau: f32| if seeded { 1. } else { 1. - (-dt / tau).exp() };
    if !sky.locked {
        sky.age += dt;
        sky.hour = match sky.clock {
            1 => sky.hour + dt * (24. / (DAYS[sky.day_length as usize] as f32 * 60.)),
            2 => local_change(sky.hour, crate::sys::local_hour(), dt),
            _ => sky.hour,
        }
        .rem_euclid(24.);
        let [rain, cloud, mist, storm, wind] = sky.target(spec);
        let k = blend(2.1);
        for (v, target) in [
            (&mut sky.rain, rain),
            (&mut sky.clouds, cloud),
            (&mut sky.mist, mist),
            (&mut sky.storm, storm),
            (&mut sky.mask, if sky.mode == 0 { 1. } else { 0. }),
        ] {
            *v = (*v + (target - *v) * k).clamp(0., 1.)
        }
        if !seeded {
            let speed = 1.3 + wind * (5.5 + 1.4 * hash(spec.seed, 19));
            sky.travel += dt * speed;
        }
    }
    // Use the swimmer's clock here. Shelter still changes when swimming
    // under a locked sky, and both terrain work and damping stay at 5 Hz.
    if seeded || ((c.t - dt) * 5.).floor() != (c.t * 5.).floor() {
        let target = windbreak(spec, c.eye, sky.direction);
        let ease = if seeded {
            1.
        } else {
            1. - (-0.2f32 / 1.1).exp()
        };
        sky.shelter += (target - sky.shelter) * ease;
        sky.shelter = sky.shelter.clamp(0., 1.);
    }
    (sky.local_rain, sky.shade) = sky.local(c.eye);
    let full = sky.target(spec)[4];
    let target =
        (full * (1. - 0.76 * sky.shelter) + load * 0.052 * (1. - sky.shelter)).clamp(0., 1.);
    // One low-pass filter integrates weather and the aggregate activity
    // signal. Nothing else adds CPU load to the vegetation or spray.
    sky.wind = (sky.wind + (target - sky.wind) * blend(1.6)).clamp(0., 1.);
    let rough = (sky.wind * 0.84 + 0.16 * sky.local_rain).clamp(0., 1.);
    c.rain =
        (c.rain + (rough - c.rain) * blend(if rough > c.rain { 3.6 } else { 15. })).clamp(0., 1.);
    c.day = 0.04 + 0.96 * ramp(-0.13, 0.53, sky.sun_vector().y);
    c.band = sky.travel;
    sky.cues(spec);
}

// This samples only total busy CPU time once per second. No process names
// or load measurements are written to a world. Diagnostics run without it.
#[derive(Default)]
pub struct Activity {
    stamp: f32,
    prev: Option<(u64, u64)>,
    level: f32,
}
impl Activity {
    pub fn sample(&mut self, t: f32) -> f32 {
        #[cfg(windows)]
        if self.prev.is_none() || t - self.stamp > 1. {
            use windows_sys::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};
            self.stamp = t;
            let empty = FILETIME {
                dwHighDateTime: 0,
                dwLowDateTime: 0,
            };
            let (mut idle, mut kernel, mut user) = (empty, empty, empty);
            // SAFETY: all three output buffers are live, distinct FILETIMEs.
            if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0 {
                let ticks =
                    |x: FILETIME| ((x.dwHighDateTime as u64) << 32) | x.dwLowDateTime as u64;
                let now = (ticks(idle), ticks(kernel) + ticks(user));
                if let Some(old) = self.prev.replace(now) {
                    let d = now.1.saturating_sub(old.1);
                    if d > 0 {
                        self.level =
                            (1. - now.0.saturating_sub(old.0) as f32 / d as f32).clamp(0., 1.);
                    }
                }
            }
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storm_and_overcast_change_together_across_a_moving_front() {
        let spec = world::DEFAULT;
        let mut s = Sky::new(spec);
        s.mask = 1.;
        s.rain = 1.;
        s.clouds = 0.76;
        let d = vec3(s.direction.cos(), 0., s.direction.sin());
        let p = d * s.travel;
        let q = p + d * 185.;
        let (wet, shadow) = s.local(p);
        let (dry, sun) = s.local(q);
        assert!(wet > 0.99 && dry < 0.01 && shadow > sun);
        s.travel += 185.;
        assert!(s.local(p).0 < 0.01 && s.local(q).0 > 0.99);
        assert_eq!(s.local(q).0, s.local(q + d * 480.).0);
    }
    #[test]
    fn automatic_is_seeded_and_crosses_cycle_boundaries_without_steps() {
        let spec = world::DEFAULT;
        let mut a = Sky::new(spec);
        assert_eq!(a, Sky::new(spec));
        assert_ne!(
            a,
            Sky::new(world::Spec {
                seed: spec.seed + 101,
                ..spec
            })
        );
        a.age = spec.period() - 0.02;
        let near = a.target(spec);
        a.age += 0.04;
        assert_eq!(near, a.target(spec));
    }
    #[test]
    fn local_time_uses_short_way_across_midnight_and_never_jumps() {
        assert!(local_change(23.9, 0.1, 0.05) > 23.9);
        assert!(local_change(0.1, 23.9, 0.05) < 0.1);
        assert!((local_change(1., 13., 0.01) - 1.).abs() <= 0.002);
    }
    #[test]
    fn opt_in_lightning_is_independent_of_thunder_and_cannot_be_held() {
        let spec = world::DEFAULT;
        let mut sky = Sky::new(spec);
        sky.storm = 1.;
        sky.local_rain = 1.;
        sky.age = 0.36;
        sky.cues(spec);
        assert_eq!(sky.flash, 0.);
        sky.flashes = 1;
        sky.cues(spec);
        let dim = sky.flash;
        assert!(dim > 0. && dim <= 0.16 && sky.thunder == 0.);
        sky.flashes = 2;
        sky.cues(spec);
        assert!(sky.flash > dim);
        sky.locked = true;
        sky.cues(spec);
        assert_eq!(sky.flash, 0.);
        sky.locked = false;
        sky.age = 4.;
        sky.flashes = 0;
        sky.cues(spec);
        assert!(sky.thunder > 0. && sky.flash == 0.);
    }
    #[test]
    fn malformed_forecasts_are_rejected() {
        let mut json = Sky::new(world::DEFAULT).encode();
        json["rain"] = json!(2);
        assert!(Sky::decode(&json).is_none());
        json["rain"] = json!(1);
        json["day_length"] = json!(99);
        assert!(Sky::decode(&json).is_none());
    }
}
