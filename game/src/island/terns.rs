//! Small flocks of black-capped terns over the mouths of sheltered bays.
//! The radial flight plane is fixed in the world. Wings, banking and glides
//! are evaluated on the GPU and stop with the simulation clock.
use super::*;
use crate::util::Rng;
use std::f32::consts::{PI, TAU};
const TERN: f32 = 24.;

fn bird(m: &mut Mesh, centre: Vec3, phase: f32, rate: f32, s: f32) {
    let first = m.vtx.len();
    let white = vec3(0.99, 0.995, 1.);
    let pearl = vec3(0.83, 0.88, 0.94);
    let ash = vec3(0.52, 0.60, 0.71);
    let cap = vec3(0.073, 0.096, 0.13);
    let rust = vec3(0.95, 0.34, 0.06);
    let v = |m: &mut Mesh, q: Vec3, n: Vec3, col: Vec3| {
        let pigment = tidepool::skin_payload(col, q * 10.);
        let i = m.v(centre + q * s, n, pigment, TERN, 1.);
        m.motion([centre.x, centre.z, phase, rate]);
        i
    };
    // Body rings run from the tapered rump through the cheek to the bill.
    let body = [
        (-0.202, 0.012, 0.009, 0.008),
        (-0.146, 0.002, 0.039, 0.032),
        (-0.08, 0.0, 0.059, 0.053),
        (0.022, 0., 0.065, 0.062),
        (0.084, 0.012, 0.051, 0.050),
        (0.117, 0.040, 0.043, 0.044),
        (0.147, 0.053, 0.044, 0.042),
        (0.170, 0.054, 0.035, 0.033),
        (0.183, 0.05, 0.020, 0.021),
        (0.185, 0.045, 0.017, 0.011),
        (0.235, 0.041, 0.007, 0.006),
        (0.282, 0.036, 0.001, 0.001),
    ];
    let start = m.vtx.len() as u32;
    for (j, &(z, y, w, h)) in body.iter().enumerate() {
        for k in 0..16 {
            let a = k as f32 * TAU / 16.;
            let q = vec3(w * a.cos(), y + h * a.sin(), z);
            let n = vec3(a.cos(), a.sin(), (j as f32 - 3.).clamp(-1., 1.) * 0.29).normalize();
            let c = if j >= 9 {
                if j == 11 {
                    cap
                } else {
                    rust
                }
            } else if j >= 5 && a.sin() > 0.01 {
                cap
            } else if a.sin() > 0.45 && j < 5 {
                pearl
            } else {
                white
            };
            let i = v(m, q, n, c);
            if j > 0 {
                let b = start + 16 * j as u32 + (k + 1) % 16;
                m.quad(i - 16, b - 16, b, i);
            }
        }
    }
    // Cambered wing, bent wrist, dark-tipped primary feathers, forked tail.
    for d in [-1., 1.] {
        let section = |m: &mut Mesh, x: f32, z: f32, w: f32, y: f32, col: Vec3, prev: bool| {
            for j in 0..=6 {
                let f = j as f32 / 6.;
                let high = (PI * f).sin().max(0.).sqrt();
                let q = vec3(x * d, y + w * 0.09 * high, z + w * f);
                let n = vec3(-0.15 * d, 1., 0.42 * (f - 0.5)).normalize();
                let i = v(m, q, n, if j == 0 { col * 0.81 } else { col });
                if prev && j > 0 {
                    if d > 0. {
                        m.quad(i - 8, i - 7, i, i - 1);
                    } else {
                        m.quad(i - 8, i - 1, i, i - 7);
                    }
                }
            }
        };
        for (j, (x, y, z, w, c)) in [
            (0.027, 0.016, -0.099, 0.16, pearl),
            (0.107, 0.051, -0.103, 0.177, white),
            (0.21, 0.089, -0.052, 0.161, white),
            (0.266, 0.082, -0.035, 0.150, pearl),
            (0.326, 0.060, -0.045, 0.130, white),
            (0.427, 0.012, -0.084, 0.091, pearl),
            (0.52, -0.022, -0.128, 0.052, ash),
            (0.623, -0.042, -0.203, 0.002, cap),
        ]
        .into_iter()
        .enumerate()
        {
            section(m, x, z, w, y, c, j > 0)
        }
        for j in 0..6 {
            let f = j as f32 / 5.;
            let x = 0.291 + 0.157 * f;
            section(
                m,
                x,
                -0.041 - 0.047 * f,
                0.056,
                0.073 - 0.075 * f,
                pearl,
                false,
            );
            section(
                m,
                x + 0.084,
                -0.127 - 0.047 * f,
                0.044,
                0.013 - 0.062 * f,
                ash,
                true,
            );
            section(
                m,
                x + 0.113,
                -0.16 - 0.039 * f,
                0.001,
                0.006 - 0.064 * f,
                cap,
                true,
            );
        }
        section(m, 0., -0.23, 0.108, 0.012, pearl, false);
        section(m, 0.048, -0.258, 0.092, 0.021, white, true);
        section(m, 0.094, -0.342, 0.004, 0.035, white, true);
    }
    salvage::anchored(m, centre, s * 0.25, "Tern", first);
}

pub(super) fn build(m: &mut Mesh, i: i32, j: i32) {
    let spec = world::active();
    if spec.generator < 5 {
        return;
    }
    for (entry, at) in lagoon::coves(spec.seed) {
        let d = (entry - at).with_y(0.).normalize_or_zero();
        let seed = world::key(
            spec.seed,
            0x7465726e,
            entry.x.floor() as i32,
            entry.z.floor() as i32,
            0,
        );
        let mut g = Rng::new(seed);
        if !g.chance(0.74) {
            continue;
        }
        // Keep the entire flight circuit over water clear of the palm line.
        let r = g.range(7.2, 10.8);
        let tile = |p: Vec3| ((p.x / 64.).floor() as i32, (p.z / 64.).floor() as i32);
        if tile(entry) != (i, j) {
            continue;
        }
        let mut center = None;
        for k in 0..6 {
            let c = entry + d * (0.7 + k as f32 * 3.1) + d.cross(Vec3::Y) * g.sym() * 3.;
            if (c.x / 64.).floor() as i32 != i || (c.z / 64.).floor() as i32 != j {
                continue;
            }
            if (0..64).all(|j| {
                let a = j as f32 * TAU / 64.;
                let p = c + vec3(a.cos(), 0., a.sin()) * r;
                terrain::rock_top(p.x, p.z) < -1.35
            }) {
                center = Some(c);
                break;
            }
        }
        let Some(c) = center else { continue };
        let rate = if g.chance(0.5) { 1. } else { -1. } * 5.31 / r;
        let lead = g.range(0., TAU);
        let count = 2 + g.below(3);
        for k in 0..count {
            let phase = lead + k as f32 * 0.57 + g.sym() * 0.09;
            bird(
                m,
                c.with_y(3.15 + k as f32 * 0.64 + g.sym() * 0.36),
                phase,
                rate,
                g.range(0.75, 1.07),
            );
        }
        if std::env::var_os("MOONVEIL_COAST_LOG").is_some() {
            eprintln!("Terns {count} {c:?} radius {r} rate {rate} phase {lead}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_wings_fit_a_tern_flight_lane() {
        let mut m = Mesh::default();
        bird(&mut m, Vec3::ZERO, 0.3, -0.61, 1.);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
        for v in m.vtx {
            assert!(Vec3::from(v.n).is_normalized() && Vec3::from(v.p).length() < 0.72);
        }
    }
}
