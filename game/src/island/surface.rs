//! Comfort and entry state only. The sea itself has no mutable simulation
//! state, so a saved view, a moving swimmer and a regenerated tile agree.
use super::*;
use std::sync::atomic::{AtomicU32, Ordering};
const FX: u32 = 4;
const SOUND: u32 = 8;
static OPTIONS: AtomicU32 = AtomicU32::new(1 | FX);
pub fn mode() -> u32 {
    OPTIONS.load(Ordering::Relaxed) & 3
}
pub fn effects() -> bool {
    OPTIONS.load(Ordering::Relaxed) & FX != 0
}
pub fn enabled() -> bool {
    OPTIONS.load(Ordering::Relaxed) & SOUND != 0
}
// Only used in the isolated rendering verification process.
pub(super) fn review_mode(m: u32, fx: bool) {
    OPTIONS.store((m % 3) | if fx { FX } else { 0 }, Ordering::Relaxed);
}
pub fn particles() -> u32 {
    (OPTIONS.load(Ordering::Relaxed) >> 4) & 3
}
pub fn caustics() -> u32 {
    (OPTIONS.load(Ordering::Relaxed) >> 6) & 3
}
pub(super) fn review_caustics_off() {
    OPTIONS.fetch_or(128, Ordering::Relaxed);
}
pub fn restore() {
    if let Ok(root) = library::directory() {
        if let Some(v) = std::fs::read_to_string(root.join("tide-options.txt"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .filter(|v| *v < 192 && (v >> 4) & 3 < 3 && v & 3 < 3)
        {
            OPTIONS.store(v, Ordering::Relaxed);
        }
    }
}
pub fn change(which: u8) -> std::io::Result<()> {
    let bits = OPTIONS.load(Ordering::Relaxed);
    let value = match which {
        0 => (bits & !3) | ((mode() + 1) % 3),
        1 => bits ^ FX,
        3 => (bits & !48) | (((particles() + 1) % 3) << 4),
        4 => (bits & !192) | (((caustics() + 1) % 3) << 6),
        _ => bits ^ SOUND,
    };
    OPTIONS.store(value, Ordering::Relaxed);
    let root = library::directory().map_err(std::io::Error::other)?;
    std::fs::create_dir_all(&root)?;
    std::fs::write(root.join("tide-options.txt"), value.to_string())
}
pub fn exposure(x: f32, z: f32) -> f32 {
    let k = ((vec2(0.85 * x, z).length() - z.max(0.) * 0.28 - 31.) / 48.).clamp(0., 1.);
    0.23 + 0.77 * k * k * (3. - 2. * k)
}
// The shoal planner reserves room for a storm anywhere in the world.
// The coefficients match the four components in shared.wgsl.
pub fn trough(x: f32, z: f32) -> f32 {
    -0.59 * 1.78 * exposure(x, z)
}
#[derive(Debug, Clone, Copy)]
pub struct State {
    pub foot: bool,
    pub fall: f32,
    pub jump_held: bool,
    pub emerged: f32,
    pub immersed: f32,
    previous: f32,
    pub(super) last: f32,
    pub(super) tracking: bool,
}
impl Default for State {
    fn default() -> Self {
        Self {
            foot: false,
            fall: 0.,
            jump_held: false,
            emerged: -99.,
            immersed: -99.,
            previous: 0.,
            last: -1.,
            tracking: false,
        }
    }
}
pub fn immersion(c: Camera) -> f32 {
    let k = ((c.sea() - c.eye.y + 0.205) / 0.41).clamp(0., 1.);
    k * k * (3. - 2. * k)
}
pub fn floating(c: &mut Camera) {
    let sea = c.sea();
    let comfort = mode();
    let delta = c.t - c.motion.last;
    let amplitude = (0.16 + 0.43 * c.rain) * exposure(c.eye.x, c.eye.z);
    let aim = match comfort {
        0 => sea + 0.42,
        1 => 0.42 + 0.64 * sea + 0.13 * amplitude,
        _ => 0.33 + 1.78 * amplitude,
    };
    let follow = if c.motion.tracking && (0.0..=0.24).contains(&delta) {
        1. - (-delta * if comfort == 0 { 13. } else { 6.8 }).exp()
    } else {
        1.
    };
    // A steady horizon can be over a metre above a trough. Limit the
    // handoff to ordinary swimming speed, even in a storm at 60 Hz.
    let limit = if c.motion.tracking && (0.0..=0.24).contains(&delta) {
        delta * 3.5
    } else {
        4.
    };
    let step = ((aim - c.eye.y) * follow).clamp(-limit, limit);
    c.eye.y = (c.eye.y + step).clamp(sea + 0.209, 1.50);
    c.motion.tracking = true;
    c.motion.last = c.t;
}
pub fn crossing(c: &mut Camera) {
    let y = c.eye.y - c.sea();
    let dt = c.t - c.motion.last;
    if c.motion.last >= 0. && (0.0..=0.25).contains(&dt) {
        if y >= 0.045 && c.motion.previous < 0. {
            c.motion.emerged = c.t;
            c.motion.immersed = -99.;
        }
        if y <= -0.045 && c.motion.previous > 0. {
            c.motion.immersed = c.t;
            c.motion.emerged = -99.;
        }
    } else {
        c.motion.emerged = -99.;
        c.motion.immersed = -99.;
    }
    if y.abs() >= 0.045 {
        c.motion.previous = y;
    }
    c.motion.last = c.t;
}
pub fn uniform(c: Camera, g: u32) -> [f32; 4] {
    let elapsed = |v: f32| {
        if effects() && v >= 0. && v <= c.t {
            (c.t - v).min(99.)
        } else {
            99.
        }
    };
    [
        if g >= 4 { 1. } else { 0. },
        if g >= 5 { 1. } else { 0. },
        elapsed(c.motion.emerged),
        elapsed(c.motion.immersed),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trough_bound_in_all_weather() {
        for (x, z) in [(0., 54.), (783., -941.), (-64., 112.)] {
            for n in 0..3000 {
                let y = wave(x, z, n as f32 / 30., 1.);
                assert!(y >= trough(x, z) && y <= -trough(x, z));
            }
        }
    }
    #[test]
    fn shading_and_cpu_share_phase() {
        let shader = include_str!("shared.wgsl");
        for term in [
            "(.255,.169))-1.73*t",
            "(-.34,.408))-2.28*t",
            "(.835,.233))-2.92*t",
            "(-.62,1.21))-3.65*t",
        ] {
            assert!(shader.contains(term));
        }
    }
}
