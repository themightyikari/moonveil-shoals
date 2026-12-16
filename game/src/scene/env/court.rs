//! The causeway, the sediment in the old harbour and Regent's shelter.
use super::*;
use glam::vec3 as v;

pub(super) fn height(x: f32, z: f32) -> f32 {
    let a = fbm2(x * 0.155, z * 0.13, 4, 385) - 0.5;
    let b = fbm2(0.48 * x, 0.4 * z, 3, 939) - 0.5;
    let archway = 0.5 + 0.5 * (0.20 * z).cos();
    let sand = 0.67 * a
        + 0.21 * b
        + 0.14 * (z * 0.86 + x * 0.44 + 2.8 * a).sin()
        + 0.047 * (z * 5.1 + x * 2.4 + 5.0 * b + 1.75 * (0.76 * x).cos()).sin();
    let quay = smoothstep(58., 71., -z);
    let galley = (((x - 4.) * 0.22 - z - 72.) / 2.9).powi(2) + ((x - 4.) / 9.1).powi(2);
    let steps = 0.69 * smoothstep(61., 51., -z) * smoothstep(6., 15., x);
    let side = 2.7 * smoothstep(15., 29., x.abs()) + smoothstep(80., 93., -z) * 3.3;
    let bed = -4.87 - quay * 0.78
        + steps
        + side
        + sand
        + 0.38 * (1. - smoothstep(41., 49., -z)) * archway
        - 0.42 * (-galley).exp()
        + 0.13 * (-(galley - 1.35).powi(2) * 4.).exp();
    let terrace = ((x - 4.) / 3.1).abs().max(((z + 53.) / 2.8).abs());
    lerp(-4.9, bed, smoothstep(0.85, 1.42, terrace))
}
// Hollow cup sponges grow in clusters over the fractured stone. The inside
// wall turns in under a scalloped lip, which picks up the reef's glow.
fn cups(m: &mut Mb, rng: &mut Rng, anchor: Vec3, scale: f32) {
    const N: u32 = 15;
    for j in 0..7 {
        let phase = j as f32 * 2.4;
        let dir = v(phase.sin(), 0., phase.cos());
        let d = (j as f32).sqrt();
        let base = anchor + dir * d * scale * 0.39;
        let q = Quat::from_rotation_arc(Vec3::Y, (Vec3::Y + dir * d * 0.182).normalize());
        let h = scale * (1.53 - 0.26 * d) * rng.range(0.81, 1.36);
        let r = scale * rng.range(0.23, 0.41);
        let k = m.verts.len() as u32;
        for (row, (y, rho, slope, col, light)) in [
            (0., 0.85, 0., 0x762222, 0.),
            (0.37, 0.79, 0.1, 0xae241e, 0.12),
            (0.74, 1., -0.17, 0xdf3821, 0.22),
            (0.94, 1.1, -0.1, 0xef5636, 0.45),
            (1., 0.94, 1., 0xffba73, 0.94),
            (0.95, 0.72, 0.1, 0xff7036, 0.55),
            (0.80, 0.52, 0., 0x891312, 0.),
            (0.42, 0.001, 1., 0x2f0b13, 0.),
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..N {
                let a = TAU * i as f32 / N as f32;
                let ray = v(a.sin(), 0., a.cos());
                let wave = (3. * a + phase).sin() * 0.054 + (5. * a).cos() * 0.032;
                let p = ray * (r * rho * (1. + wave)) + Vec3::Y * (h * y * (1. + wave * y));
                let sign = if row >= 5 { -1. } else { 1. };
                let n = (ray * sign * (1. - slope) + Vec3::Y * slope).normalize();
                m.v(
                    base + q * p,
                    q * n,
                    mul3(hex(col), 0.95 + wave),
                    12.,
                    [0., 0., light, 3.],
                );
                if row > 0 {
                    let a = k + (row as u32 - 1) * N;
                    let b = a + (i + 1) % N;
                    m.quad(a + i, b, b + N, a + i + N);
                }
            }
        }
    }
}

fn abutments(m: &mut Mb, rng: &mut Rng) {
    use marble::{block, drum};
    // One end has dropped onto broken wall courses. The opposite end is
    // still caught on the capital of a listing, partly buried column.
    for (p, r, yaw, roll, dye) in [
        (
            v(1.34, -4.76, -54.8),
            v(0.76, 0.36, 0.98),
            0.12,
            0.04,
            0x847863,
        ),
        (
            v(1.51, -4.25, -54.9),
            v(0.58, 0.24, 0.83),
            -0.16,
            0.01,
            0xc5ad87,
        ),
        (
            v(1.42, -3.91, -54.8),
            v(0.69, 0.15, 0.88),
            0.07,
            -0.03,
            0x927d62,
        ),
        (
            v(1.52, -3.53, -54.83),
            v(0.59, 0.28, 0.85),
            0.09,
            0.12,
            0xb99f77,
        ),
        (
            v(0.74, -4.39, -54.34),
            v(0.52, 0.47, 0.67),
            0.34,
            -0.5,
            0x8e8268,
        ),
        (
            v(0.29, -4.83, -55.25),
            v(0.63, 0.49, 0.42),
            -0.44,
            0.32,
            0x998464,
        ),
        (
            v(7.21, -4.72, -54.81),
            v(0.72, 0.44, 0.71),
            -0.35,
            0.21,
            0x8f8162,
        ),
        (
            v(7.26, -4.12, -54.97),
            v(0.62, 0.32, 0.62),
            0.25,
            -0.38,
            0xb19b72,
        ),
        (
            v(7.89, -4.51, -55.86),
            v(0.78, 0.31, 0.48),
            0.79,
            -0.68,
            0xb4a17f,
        ),
    ] {
        block(
            m,
            p,
            r,
            Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll),
            dye,
        );
    }
    let q = Quat::from_rotation_z(0.094) * Quat::from_rotation_x(0.076);
    let base = v(6.69, -5.19, -55.11);
    for (y, r, h, flutes) in [
        (0., 0.65, 0.37, false),
        (0.34, 0.562, 0.92, true),
        (1.24, 0.535, 0.82, true),
        (2.03, 0.57, 0.10, false),
        (2.11, 0.65, 0.18, false),
    ] {
        drum(m, base + q * Vec3::Y * y, q, r, h, 0., flutes);
    }
    block(
        m,
        base + q * Vec3::Y * 2.36,
        v(0.71, 0.155, 0.75),
        q,
        0xe1c596,
    );
    // Below the cap keep even the loose stones outside the lobster's full
    // walk, including its left antenna on the return leg into the shade.
    for j in 0..64 {
        let side = if j % 2 == 0 { -1. } else { 1. };
        let x = 4. + side * rng.range(3.23, 4.33);
        let z = rng.range(-56.37, -53.17);
        let s = rng.range(0.064, 0.38);
        let r = v(s, s * rng.range(0.34, 1.), s * rng.range(0.5, 1.24));
        let q = Quat::from_rotation_y(rng.sym() * 2.4) * Quat::from_rotation_z(rng.sym() * 0.66);
        block(
            m,
            v(x, height(x, z) + 0.21 * s, z),
            r,
            q,
            [0x927953, 0x677154, 0xbba784, 0x7c7260][j % 4],
        );
    }
    cups(m, rng, v(0.84, -4.19, -54.12), 0.34);
    cups(m, rng, v(7.45, -4.08, -54.78), 0.37);
}

fn cornice(m: &mut Mb, rng: &mut Rng) {
    // Work along the local course, then roll the entire piece onto the
    // broken abutments. Split each moulding along the same diagonal fault.
    let first = m.verts.len();
    for (row, (y, half, depth, dye)) in [
        (0.046, 0.055, 0.969, 0xb8a07c),
        (0.114, 0.024, 1.018, 0xe3c595),
        (0.29, 0.17, 0.936, 0x9a8260),
        (0.461, 0.036, 0.994, 0xe8c695),
        (0.523, 0.061, 0.961, 0x786f56),
        (0.614, 0.05, 1.052, 0xd3ba8e),
        (0.684, 0.036, 1.087, 0xf5d9ae),
        (0.742, 0.05, 0.985, 0xa19270),
    ]
    .into_iter()
    .enumerate()
    {
        for (left, right) in [(-3.26, 0.355), (0.388, 3.33)] {
            let k = m.verts.len();
            marble::block(
                m,
                v(0.5 * (right + left), y, 0.),
                v(0.5 * (right - left), half, depth),
                Quat::IDENTITY,
                dye,
            );
            for vert in &mut m.verts[k..] {
                let mut p = Vec3::from(vert.pos);
                let u = (p.x - left) / (right - left);
                let fault = -0.249 * p.z + 0.067 * (10. * p.z + 4.6 * p.y).sin() + 0.052 * p.y;
                let end =
                    0.29 * p.z + 0.18 * (5. * p.z + 6. * p.y).cos() + 0.06 * (21. * p.z).sin();
                let lost = if row > 4 {
                    0.075 * (row as f32 - 4.)
                } else {
                    0.
                };
                let offsets = if left < 0. {
                    (end + lost, fault)
                } else {
                    (fault, -end - 1.4 * lost)
                };
                p.x += lerp(offsets.0, offsets.1, u);
                if left > 0. {
                    p.y += 0.046;
                    p.z -= 0.064;
                }
                vert.pos = p.to_array();
            }
        }
    }
    let mut trim = landmarks::Model { mb: m, mat: 10. };
    // Running scroll in raised relief and an interrupted course of teeth.
    for j in 0..10 {
        let x = -2.36 + 0.56 * j as f32;
        let at = if j < 5 {
            v(x, 0.289, 0.938)
        } else {
            v(x, 0.335, 0.874)
        };
        if j != 8 {
            trim.curve(
                23,
                |t| {
                    let a = 8.7 * t + 0.44;
                    at + v(
                        (0.258 - 0.223 * t) * a.cos(),
                        (0.124 - 0.109 * t) * a.sin(),
                        0.,
                    )
                },
                0.024,
                0xe4c28d,
            );
        }
        for k in [-1., 0., 1.] {
            if rng.f32() < 0.22 {
                continue;
            }
            let top = at + v(k * 0.18, 0.23, 0.073);
            marble::block(
                trim.mb,
                top,
                v(0.059, 0.053, 0.062),
                Quat::from_rotation_z(0.038 * rng.sym()),
                0xe6cea8,
            );
        }
    }
    // Copper-red tube colonies, interrupted patches of lichen and shells
    // leave most of the pale stone visible from Regent's overhead view.
    for (x, z, size) in [
        (-2.34, -0.26, 0.37),
        (-1.83, 0.36, 0.19),
        (-0.72, -0.6, 0.25),
        (0.89, 0.5, 0.15),
        (1.71, -0.39, 0.4),
        (2.4, -0.34, 0.19),
    ] {
        let base = v(x, if x < 0. { 0.776 } else { 0.822 }, z);
        for j in 0..19 {
            let r = size * rng.range(0.11, 0.57);
            let d = v(rng.sym() * 1.1, 0., rng.sym()) * size;
            trim.oval(
                base + d,
                v(r, r * 0.32, r * 0.77),
                Quat::from_rotation_y(j as f32),
                [0x496a50, 0x815039, 0xa77b54, 0x7c8e5c][j % 4],
                1,
            );
        }
        cups(trim.mb, rng, base - Vec3::Y * 0.048, size);
    }
    let q =
        Quat::from_rotation_y(0.083) * Quat::from_rotation_z(0.128) * Quat::from_rotation_x(-0.045);
    for vert in &mut m.verts[first..] {
        vert.pos = (v(4., -3.018, -54.88) + q * Vec3::from(vert.pos)).to_array();
        vert.nrm = (q * Vec3::from(vert.nrm)).to_array();
    }
}

pub(super) fn build(mb: &mut Mb, seed: u64) {
    let mut colony = Rng::new(seed ^ 290784);
    abutments(mb, &mut colony);
    cornice(mb, &mut colony);
    let mut rng = Rng::new(seed ^ 124891);
    let mut m = landmarks::Model { mb, mat: 10. };
    // Rows of shell, tesserae and grit settle around the exposed pavement.
    for _ in 0..245 {
        let cx = rng.range(-16.6, 18.8);
        let cz = rng.range(-82., -40.);
        for j in 0..12 {
            let u = rng.sym() * 1.66;
            let x = cx + u;
            let z = cz + 0.26 * u + 0.14 * u * u + rng.sym() * 0.48;
            if (x - 4.).abs() < 3. && (z + 53.).abs() < 2.84 {
                continue;
            }
            let r = rng.range(0.027, 0.105) * if j == 0 { 2.24 } else { 1. };
            let pos = v(x, height(x, z) - r * 0.08, z);
            let col = [0xf0dbb6, 0x9e8a61, 0xaba88b, 0x759c87, 0xc7915a, 0x6d746e][j % 6];
            if j == 1 || j == 6 {
                m.block(pos, v(r, 0.31 * r, r * 0.7), col);
            } else {
                m.oval(
                    pos,
                    v(r, r * 0.46, r * rng.range(0.42, 1.2)),
                    Quat::from_rotation_y(4. * u),
                    col,
                    if j == 0 { 1 } else { 0 },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regents_walk_stays_clear_below_the_cornice() {
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        let mut rng = Rng::new(7 ^ 290784);
        abutments(&mut m, &mut rng);
        cornice(&mut m, &mut rng);
        assert!(m
            .verts
            .iter()
            .all(|p| Vec3::from(p.pos).is_finite() && Vec3::from(p.nrm).is_normalized()));
        for tri in m.idx.chunks_exact(3) {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            for &i in tri {
                let p = Vec3::from(m.verts[i as usize].pos);
                lo = lo.min(p);
                hi = hi.max(p);
            }
            // At the back Regent is under the beam. Out in front the
            // antennae sweep farther right as the body emerges.
            if lo.y < -3.45 {
                let right = if hi.z > -53.6 { 6.45 } else { 5.7 };
                assert!(hi.x < 2.3 || lo.x > right, "obstruction at {lo:?} – {hi:?}");
            }
        }
    }
}
