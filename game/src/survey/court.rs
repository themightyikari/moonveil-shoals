//! Continuous paths for the native review. All tracks use the real collision
//! field and lens. Rendered offscreen, with the demo process sampler only.
use super::*;
use crate::dive::Dive;
use std::f32::consts::{PI, TAU};
pub(super) fn length(name: &str) -> Result<usize, String> {
    Ok(30
        * match name {
            "orbit" => 18,
            "regent" => 18,
            "passage" => 50,
            "forest" | "shelf" | "lagoon" | "ember" | "abyss" => 24,
            "descent" => 156,
            "voyage" => 132,
            "islands" => 108,
            "crossing" => 84,
            "straits" => 60,
            "controls" => 13,
            _ => return Err("Unknown court shot".into()),
        })
}
fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn pose(name: &str, t: f32) -> (Vec3, f32, f32) {
    match name {
        "abyss" => {
            let u = t / 24.;
            let z = -376.76 - 23.85 * (u - 0.047 * (TAU * u).sin());
            let bell = |centre: f32, width: f32| (-((t - centre) / width).powi(2)).exp();
            let clock = bell(8.4, 3.1);
            let crystal = bell(15.4, 3.04);
            let pilot = vec3(
                -0.95 * clock + 1.15 * crystal - 0.88 * ease((t - 17.) / 7.),
                -0.32 - 1.03 * clock - 0.49 * crystal - 0.82 * u,
                z,
            );
            (
                pilot,
                -0.806 * clock + 0.89 * crystal + 0.105 * ease((t - 17.) / 7.),
                -0.154 - 0.064 * clock + 0.12 * crystal - 0.089 * ease((t - 18.) / 6.),
            )
        }
        "ember" => {
            let u = t / 24.;
            let z = -291.7 - 26.2 * (u - 0.056 * (TAU * u).sin());
            let left = (-((t - 11.4) * 0.339).powi(2)).exp();
            let right = (-((t - 17.) * 0.358).powi(2)).exp();
            let pilot = vec3(
                -0.94 * left + 1.13 * right,
                0.14 - 1.52 * left - 0.85 * right - 0.41 * u,
                z,
            );
            (
                pilot,
                -0.78 * left + 0.77 * right,
                -0.18 - 0.09 * left + 0.18 * right - 0.028 * ease((t - 17.) / 7.),
            )
        }
        "lagoon" => {
            let u = t / 24.;
            let z = -217.1 - 24.3 * (u - 0.058 * (TAU * u).sin());
            let left = (-((t - 10.4) * 0.376).powi(2)).exp();
            let right = (-((t - 14.) * 0.51).powi(2)).exp();
            let pilot = vec3(
                -0.68 * left + 0.76 * right,
                0.14 - 1.31 * left - 1.49 * right - 0.25 * u,
                z,
            );
            (
                pilot,
                -0.73 * left + 1.07 * right - 0.074 * ease((t - 17.) / 7.),
                -0.135 - 0.21 * left - 0.4 * right + 0.095 * ease((t - 17.) / 7.),
            )
        }
        "shelf" => {
            let u = t / 24.;
            let z = -146. - 24.5 * (u - 0.071 * (TAU * u).sin());
            let buoy = (-((t - 10.3) * 0.32).powi(2)).exp();
            let pilot = vec3(0.56 * (TAU * u).sin(), 0.22 - 1.39 * buoy - 0.88 * u, z);
            (
                pilot,
                -0.81 * buoy + 0.19 * ease((t - 13.) / 11.),
                -0.141 - 0.18 * buoy - 0.12 * ease((t - 17.) / 7.),
            )
        }
        "straits" | "crossing" | "islands" | "voyage" | "descent" => {
            crate::cove::crossing_camera((t * 30.).round() as usize)
        }
        "forest" => {
            // One continuous dolly, looking across at the bell and then
            // following the opening in the rock towards the steamer.
            let u = t / 24.;
            let z = -92. - 27.0 * (u - 0.095 * (TAU * u).sin());
            let bell = (-((t - 10.4) * 0.33).powi(2)).exp();
            let p = vec3(-0.54 * (TAU * u).sin(), 0.49 - 1.85 * bell - 0.65 * u, z);
            (
                p,
                0.062 * u - 0.82 * bell,
                -0.12 - 0.19 * bell - 0.17 * ease((t - 17.) / 7.),
            )
        }
        "orbit" => {
            let a = TAU * t / 18. + 0.58;
            let p = vec3(
                -3. + 5.53 * a.sin(),
                -0.33 - 0.29 * (a * 2. - 1.).sin() - 0.24 * a.sin(),
                -55. + 5.84 * a.cos(),
            );
            let aim = vec3(-3., -2.02, -55.);
            let v = (aim - p).normalize();
            (p, v.x.atan2(-v.z), v.y.asin())
        }
        "regent" => {
            let pulse = (TAU * t / 18.).cos();
            let p = vec3(
                4.14 + 0.67 * pulse,
                -3.94 + 0.13 * pulse,
                -49.21 + 0.25 * pulse,
            );
            let v = (vec3(4.14, -4.36, -53.1) - p).normalize();
            (p, v.x.atan2(-v.z), v.y.asin())
        }
        _ => {
            // Constant-speed sections are joined at rest for each pan.
            let knots = [
                (0., vec3(10.6, -1., -13.), 0., 0.),
                (7., vec3(10.6, -0.1, -29.), -0.1, -0.12),
                (14., vec3(10.6, -0.1, -29.), TAU - 0.1, -0.12),
                (21., vec3(2.1, 0., -46.), TAU - 0.45, -0.18),
                (26., vec3(3.4, 0.38, -54.), TAU - 1.43, -0.34),
                (32., vec3(6.2, 1.41, -64.2), TAU - 0.24, -0.48),
                (36., vec3(6.2, 1.41, -64.2), TAU + PI + 0.35, -0.28),
                (42., vec3(2.1, 0., -46.), TAU + PI - 0.35, -0.07),
                (50., vec3(10.6, -0.1, -26.), TAU + PI, 0.),
            ];
            let i = knots[1..].partition_point(|k| k.0 < t);
            let (start, p, a, b) = knots[i];
            let (end, q, c, d) = knots[i + 1];
            let k = ease((t - start) / (end - start));
            (p.lerp(q, k), a + (c - a) * k, b + (d - b) * k)
        }
    }
}
pub(super) fn frame(name: &str, i: usize, d: &mut Dive, h: &mut Helm) -> Result<(), String> {
    if name == "controls" {
        h.hidden = false;
        h.wall_session = true;
        h.behind_icons = i < 90 || i >= 237;
        h.panel = if (30..90).contains(&i) { 1 } else { 0 };
        match i {
            90 => d.jump(1),
            91..=236 => {
                let u = (i - 91) as f32 / 146.;
                d.tick(
                    1. / 30.,
                    vec3(-0.32, 0.07, 0.03) * (PI * u).sin(),
                    glam::vec2(0.16, -0.036) * (PI * u).sin() / 30.,
                    false,
                );
            }
            237 => d.hold(),
            321 => d.home(),
            _ => d.tick(1. / 30., Vec3::ZERO, glam::Vec2::ZERO, false),
        }
        return Ok(());
    }
    let (p, yaw, pitch) = pose(name, i as f32 / 30.);
    if !d.water.clear(p) {
        return Err(format!("{name} blocked at {i} {p:?}"));
    }
    d.inspect(p, yaw, pitch);
    Ok(())
}
#[test]
fn court_dailies_follow_clear_water() {
    let mut d = Dive::new(&crate::scene::env::build(7));
    let mut h = Helm::default();
    let mut failures = 0;
    for film in [
        "orbit", "regent", "passage", "forest", "shelf", "lagoon", "ember", "abyss",
    ] {
        let mut blocked = false;
        for i in 0..length(film).unwrap() {
            let result = frame(film, i, &mut d, &mut h);
            if result.is_err() && !blocked {
                eprintln!("{}", result.as_ref().unwrap_err());
                failures += 1;
            }
            blocked = result.is_err();
        }
    }
    assert_eq!(failures, 0);
}
