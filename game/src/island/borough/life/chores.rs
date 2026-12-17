use super::*;
use crate::island::campart::Art;

const MAT: f32 = 113.;
const OAK: Vec3 = vec3(0.36, 0.145, 0.039);
const BRASS: Vec3 = vec3(0.83, 0.42, 0.09);
const LINEN: Vec3 = vec3(0.92, 0.776, 0.49);

pub(super) fn draw(
    m: &mut Mesh,
    role: usize,
    frame: Mat3,
    left: Vec3,
    hand: Vec3,
    stroke: f32,
    dye: Vec3,
    fine: bool,
) {
    let mut a = Art { m, fine };
    let x = frame.x_axis;
    let z = frame.z_axis;
    match role {
        1 => {
            // Hold the mortar in the supporting palm. The
            // moving hand stirs toward the centre of its open mouth.
            let pot = left + x * 0.078 - Y * 0.066;
            let scale = 0.088;
            a.vessel(
                pot,
                &[
                    (0., 0.044),
                    (0.024, 0.064),
                    (scale, 0.091),
                    (scale + 0.012, 0.093),
                    (scale + 0.016, 0.079),
                ],
                dye,
                MAT,
            );
            a.hoop(pot + Y * scale, Y, 0.091, 0.006, BRASS, MAT);
            let tip = pot + Y * (scale + 0.016) + z * (stroke - 0.5) * 0.061;
            a.rod(tip, hand.lerp(tip, -0.46), 0.015, OAK, MAT);
            a.bead(tip, Y, 0.028, 0.023, LINEN, MAT);
        }
        3 => {
            let cup = left + x * 0.059 - Y * 0.051;
            a.vessel(cup, &[(0., 0.048), (0.115, 0.06), (0.123, 0.054)], OAK, MAT);
            a.hoop(cup + Y * 0.108, Y, 0.061, 0.006, BRASS, 106.);
            let tilt = stroke * 1.18;
            let axis = Y * tilt.cos() - x * tilt.sin();
            let across = Y * tilt.sin() + x * tilt.cos();
            let jar = hand - across * 0.055;
            a.lathe(
                jar,
                axis,
                &[
                    (-0.105, 0.056),
                    (-0.011, 0.087),
                    (0.061, 0.046),
                    (0.115, 0.051),
                ],
                if fine { 16 } else { 7 },
                dye,
                MAT,
                true,
            );
            let spout = jar + axis * 0.125 - across * 0.059;
            a.rod(jar + axis * 0.085, spout, 0.021, dye, MAT);
            let pour = smooth((stroke - 0.67) / 0.22);
            if pour > 0.01 {
                a.rod(
                    spout,
                    cup + Y * 0.118,
                    0.011 * pour,
                    vec3(0.81, 0.44, 0.091),
                    MAT,
                );
            }
        }
        4 => {
            // Gather the cut stalks and draw the twine around the bundle.
            let bundle = left + x * 0.053;
            for i in 0..9 {
                let u = i as f32 * 2.4;
                let d = (x * u.sin() + z * u.cos()) * (0.20 + i as f32 * 0.022);
                let axis = (Y + d - z * 0.24).normalize();
                let tip = bundle + axis * (0.286 + 0.064 * u.sin());
                a.rod(bundle - axis * 0.156, tip, 0.006, OAK * 1.32, MAT);
                a.bead(
                    tip,
                    axis,
                    0.058,
                    0.019,
                    LINEN * (0.81 + 0.19 * u.cos()),
                    MAT,
                );
            }
            a.hoop(bundle, Y, 0.051, 0.008, dye, MAT);
            a.rod(bundle + x * 0.045, hand, 0.005, LINEN, MAT);
        }
        5 => {
            // Draw a whetstone down a blade, edge angled away from the body.
            let axis = (x + Y * 0.44).normalize();
            let guard = left + axis * 0.085;
            let tip = guard + axis * 0.55;
            a.rod(left - axis * 0.083, guard, 0.02, OAK, MAT);
            a.rod(guard - z * 0.093, guard + z * 0.093, 0.016, BRASS, MAT);
            let steel = vec3(0.52, 0.61, 0.69);
            a.lathe(
                guard,
                axis,
                &[(0., 0.038), (0.44, 0.029), (0.55, 0.001)],
                6,
                steel,
                106.,
                true,
            );
            let contact = guard.lerp(tip, 0.29 + stroke * 0.52);
            a.rod(
                hand,
                contact + Y * 0.028,
                0.022,
                vec3(0.22, 0.23, 0.24),
                MAT,
            );
        }
        8 => {
            let orb = left.lerp(hand, 0.5) + Y * (0.056 + 0.153 * stroke);
            let up = (Y + x * (stroke - 0.5)).normalize();
            a.hoop(orb, up, 0.103, 0.006, BRASS, MAT);
            a.bead(orb, up, 0.071, 0.071, dye * 2.56, 110.);
        }
        9 => {
            // The reins tighten as the stable master pulls the plait taut.
            for i in 0..3 {
                let mut p = left;
                for j in 1..=14 {
                    let u = j as f32 / 14.;
                    let angle = i as f32 * 2.094 + u * 17.;
                    let q = left.lerp(hand, u) + (Y * angle.cos() + z * angle.sin()) * 0.011
                        - Y * ((1. - stroke) * 0.083 * (u * std::f32::consts::PI).sin());
                    a.rod(p, q, 0.008, OAK * (1. + i as f32 * 0.37), MAT);
                    p = q;
                }
            }
            a.hoop(left - Y * 0.043, z, 0.048, 0.009, BRASS, 106.);
        }
        14 => {
            let ring = left - Y * 0.055;
            a.hoop(ring, z, 0.067, 0.008, BRASS, 106.);
            for i in -2..=2 {
                let t = i as f32 * 0.39;
                let at = ring + (x * t.sin() - Y * t.cos()) * 0.067;
                let end = if i == 2 {
                    hand
                } else {
                    at + x * (0.067 * t + stroke * 0.046) - Y * (0.134 + t * 0.027)
                };
                a.rod(at, end, 0.008, BRASS, 106.);
                a.rod(end, end + x * 0.024, 0.012, BRASS, 106.);
            }
        }
        15 => {
            // Hold the shaft steady while binding feathers to its tail.
            let shaft = (x + Y * 0.123).normalize();
            let tip = left - shaft * 0.275;
            a.rod(tip, left + shaft * 0.49, 0.009, OAK, MAT);
            a.lathe(
                tip,
                -shaft,
                &[(0., 0.026), (0.086, 0.002)],
                5,
                Vec3::splat(0.48),
                106.,
                true,
            );
            let tail = left + shaft * 0.408;
            for side in [-1., 1.] {
                let vane = Y * (side * 0.036);
                a.sheet(
                    [
                        tail - shaft * 0.063,
                        tail + vane,
                        tail + shaft * 0.07 + vane,
                        tail + shaft * 0.07,
                    ],
                    dye,
                    MAT,
                );
            }
            a.rod(hand, tail + shaft * (stroke * 0.068), 0.005, LINEN, MAT);
        }
        _ => {
            // Write in an open ledger. Page corners and the pen tip share
            // the same inclined plane even as the supporting hand moves.
            let across = x * 0.12;
            let along = (z + Y * 0.39).normalize() * 0.136;
            let up = along.cross(x).normalize();
            let p = left + x * 0.096 + up * 0.029;
            for side in [-1., 1.] {
                let cover = p + across * side + up * 0.021;
                for (u, color) in [(-0.017, OAK), (0., LINEN)] {
                    let q = up * u;
                    a.sheet(
                        [
                            p - along + q,
                            p + along + q,
                            cover + along + q,
                            cover - along + q,
                        ],
                        color,
                        MAT,
                    );
                }
                for i in 0..6 {
                    let line = p + along * (i as f32 * 0.24 - 0.62) + up * 0.002;
                    a.rod(
                        line + across * side * 0.14,
                        line + across * side * 0.83 + up * 0.018,
                        0.0018,
                        OAK,
                        MAT,
                    );
                }
            }
            if matches!(role, 11 | 12) {
                // Read by candlelight, lifting the taper to inspect a page.
                let wick = hand + Y * 0.135;
                a.rod(hand - Y * 0.064, wick, 0.022, LINEN, MAT);
                a.hoop(hand + Y * 0.036, Y, 0.037, 0.012, BRASS, 106.);
                a.bead(
                    wick + Y * 0.034,
                    Y,
                    0.034,
                    0.017,
                    vec3(3.3, 1.64, 0.33),
                    110.,
                );
                return;
            }
            let tip = p + across * (stroke * 1.64 - 0.82) + up * 0.012;
            let axis = (hand - tip).normalize_or(Y);
            a.rod(tip, hand + axis * 0.167, 0.006, OAK, MAT);
            a.bead(hand + axis * 0.136, axis, 0.085, 0.016, dye, MAT);
        }
    }
}
