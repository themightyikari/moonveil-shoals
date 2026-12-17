//! Grass blade midribs adapted from StayAtHomeDev's grass.glb (2023, MIT).
//! Each row is the foot in XZ, tip relative to the foot, and displacement
//! from the straight line at half length. Average the two sides at V=0
//! and V=0.5, then divide by the tallest tip (2.24 m). Keep tall blades
//! first so the shorter meshes retain the same outline.
use super::*;

const RIBS: [[f32; 8]; 10] = [
    [-0.039, -0.077, 0.132, 1.000, -0.492, -0.012, 0.030, 0.081],
    [-0.036, -0.016, -0.251, 0.985, -0.121, 0.035, 0.014, 0.016],
    [-0.033, -0.030, 0.036, 0.875, 0.262, -0.007, 0.013, -0.036],
    [-0.039, -0.045, 0.532, 0.670, 0.315, -0.057, 0.042, -0.022],
    [-0.077, 0.019, -0.704, 0.722, 0.107, 0.113, 0.055, 0.026],
    [-0.051, -0.017, -0.035, 0.741, 0.617, -0.001, 0.028, -0.031],
    [-0.061, -0.012, -0.484, 0.675, -0.337, 0.094, 0.047, 0.049],
    [-0.012, 0.022, 0.428, 0.588, 0.121, -0.083, 0.033, -0.024],
    [-0.048, -0.053, -0.017, 0.626, -0.299, -0.005, 0.015, 0.031],
    [-0.023, -0.023, -0.407, 0.500, 0.551, 0.091, 0.068, -0.125],
];

pub(super) fn blades(mesh: &mut Geometry, form: usize, level: usize) {
    let grain = form >= 3;
    let cultivar = form % 3;
    let mut rng = Rng::new(world::mix(0x5357415244 + form as u64));
    let width = [0.026, 0.020, 0.031][cultivar] * [1., 1.48, 2.40][level];
    let spread = [0.91, 0.69, 1.08][cultivar];
    let count = if grain { [24, 13, 7] } else { [34, 18, 9] };
    // Offshoots share the root instance and its soil and mowing masks.
    // Flatten the shortest shoots into single triangles first.
    for i in 0..count[level] {
        let [x, z, tx, ty, tz, bx, by, bz] = RIBS[i % RIBS.len()];
        let d = ray(GOLD * (i / RIBS.len()) as f32 + rng.sym() * 0.19);
        let side = d.cross(Y);
        let tip = d * tx + side * tz;
        let bend = d * bx + side * bz;
        let foot = d * (x + 0.04) + side * (z + 0.025);
        let (root, size) = if i < RIBS.len() {
            (foot, rng.range(0.94, 1.08))
        } else {
            let offset = ray(i as f32 * GOLD + rng.sym() * 0.36) * rng.range(0.086, 0.19);
            (offset + foot * 0.45, rng.range(0.52, 0.84))
        };
        let base = root - Y * 0.054;
        let height = size * if grain { 0.73 } else { 1.08 };
        let end = base + tip * (size * spread) + Y * (ty * height);
        let arc = bend * (size * spread) + Y * (by * height);
        let wing = tip.normalize().cross(Y) * width * rng.range(0.82, 1.2);
        let rows = match level {
            0 if i < RIBS.len() => 3,
            0 if i < 18 => 2,
            1 if i < 8 => 2,
            _ => 1,
        };
        mesh.leaf(base, end, arc, wing, rows, BLADE, rng.range(0.89, 1.21));
    }
}
