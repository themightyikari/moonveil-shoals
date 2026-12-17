//! Wild plants and small coal exposures have world-space addresses. Their
//! coordinates are stable between visits even if a path has been cleared.
use super::*;
use crate::island::garrison::mineral;
use crate::util::Rng;
use glam::Mat3;
const CELL: f32 = 7.75;
const Y: Vec3 = Vec3::Y;

fn nearby(c: Camera, radius: f32, mut visit: impl FnMut(usize, Vec3)) {
    let spec = world::active();
    if spec.generator < 11 || c.eye.y < -1. || c.eye.y > 80. {
        return;
    }
    let cell = |x: f32| (x / CELL).floor() as i32;
    for i in cell(c.eye.x - radius)..=cell(c.eye.x + radius) {
        for j in cell(c.eye.z - radius)..=cell(c.eye.z + radius) {
            let mut g = Rng::new(world::key(spec.seed, 0x414d424552, i, j, 0));
            let x = (i as f32 + g.range(0.13, 0.87)) * CELL;
            let z = (j as f32 + g.range(0.13, 0.87)) * CELL;
            if (x - c.eye.x).powi(2) + (z - c.eye.z).powi(2) > radius * radius {
                continue;
            }
            let Some(isle) = atoll::near(spec.seed, x, z) else {
                continue;
            };
            let (p, n) = terrain::bed_contact(x, z);
            if p.y < 0.35
                || n.y < 0.71
                || (p.y - c.eye.y).abs() > radius
                || p.y > terrain::height(x, z) + 0.21
                || temples::reserved(p)
                || garrison::sites::street(p)
            {
                continue;
            }
            let (u, v) = isle.local(p);
            if reserve(isle, u, v) {
                continue;
            }
            let kind = match province_at(isle, u, v, p.y) {
                Province::DarkForest => 0,
                Province::Swamp | Province::Coast => 1,
                Province::Snow | Province::Plains => 2,
                Province::Meadow => 3,
                Province::Grassland => {
                    if g.chance(0.45) {
                        0
                    } else {
                        3
                    }
                }
            };
            visit(kind, p);
        }
    }
}
pub(in crate::island) fn gather(c: Camera) -> Option<(usize, Vec3)> {
    let mut target = None;
    let mut score = 0.34;
    nearby(c, 3.25, |k, p| {
        let center = p + Y * if k == 1 || k == 3 { 0.44 } else { 0.2 };
        let ray = center - c.eye;
        let aim = ray.normalize_or_zero().dot(c.dir()) - ray.length() * 0.085;
        if aim > score && ray.length_squared() < 3.4 * 3.4 && foragers::visible(c.eye, center) {
            score = aim;
            target = Some((k, p))
        }
    });
    target
}

pub(in crate::island) fn draw_gatherables(
    m: &mut Mesh,
    c: Camera,
    mut harvested: impl FnMut(Vec3) -> bool,
) {
    nearby(c, 18., |k, p| {
        let delta = p - c.eye;
        if delta.dot(c.dir()) < -1.7 || harvested(p) {
            return;
        }
        let dist = delta.length();
        let e = ramp(18., 15., dist);
        if e < 0.04 {
            return;
        }
        let phase = p.x * 1.58 + p.z * 0.36;
        let up = Mat3::from_rotation_z(0.064 * (c.t * 1.67 + phase).sin());
        let (hue, anchor) = match k {
            0 => {
                // Split log with an amber vein, sap drops and a broken twig.
                let turn = Mat3::from_rotation_y(phase);
                mineral(
                    m,
                    p + Y * 0.12,
                    turn,
                    vec3(0.40, 0.19, 0.17) * e,
                    vec3(0.23, 0.087, 0.034),
                    20.25,
                );
                mineral(
                    m,
                    p + Y * 0.22,
                    turn * Mat3::from_rotation_z(-0.25),
                    vec3(0.13, 0.18, 0.09) * e,
                    vec3(0.94, 0.36, 0.017),
                    20.25,
                );
                for i in 0..3 {
                    mineral(
                        m,
                        p + turn * vec3(i as f32 * 0.086 - 0.13, 0.26, 0.115),
                        turn,
                        vec3(0.035, 0.048, 0.027) * e,
                        vec3(1.48, 0.61, 0.095),
                        110.,
                    );
                }
                (vec3(1.2, 0.62, 0.18), p + Y * 0.51)
            }
            2 => {
                for i in 0..5 {
                    let rot = Mat3::from_rotation_y(phase + 2.4 * i as f32);
                    mineral(
                        m,
                        p + rot * vec3(i as f32 * 0.064, 0.073, 0.),
                        rot * Mat3::from_rotation_z(-0.35),
                        vec3(0.137, 0.30 - i as f32 * 0.033, 0.15) * e,
                        vec3(0.046, 0.062, 0.089) * (0.88 + i as f32 * 0.18),
                        20.25,
                    );
                }
                (vec3(0.77, 0.86, 1.21), p + Y * 0.51)
            }
            _ => {
                let tint = if k == 1 {
                    vec3(0.56, 0.22, 1.55)
                } else {
                    vec3(1.6, 0.65, 0.055)
                };
                let leaves = if k == 1 {
                    vec3(0.068, 0.33, 0.23)
                } else {
                    vec3(0.30, 0.52, 0.12)
                };
                let h = (if k == 1 { 0.62 } else { 0.76 }) * e;
                let center = p + up * Y * h;
                mineral(
                    m,
                    (center + p) * 0.5,
                    up,
                    vec3(0.019, h * 0.54, 0.019),
                    leaves,
                    20.25,
                );
                for i in 0..if dist < 10. { 7 } else { 4 } {
                    let rot = up * Mat3::from_rotation_y(phase + 2.39 * i as f32);
                    let low = p + rot * vec3(0.105 * e, h * (0.2 + i as f32 * 0.07), 0.);
                    mineral(
                        m,
                        low,
                        rot * Mat3::from_rotation_z(-1.12),
                        vec3(0.046, 0.159, 0.056) * e,
                        leaves * (0.7 + i as f32 * 0.093),
                        20.25,
                    );
                    let axis = up * Mat3::from_rotation_y(phase + 0.898 * i as f32);
                    let tip = if k == 1 {
                        low + rot * vec3(0.074, 0.04, 0.) * e
                    } else {
                        center + axis * Vec3::X * 0.094 * e
                    };
                    mineral(
                        m,
                        tip,
                        axis,
                        if k == 1 {
                            Vec3::splat(0.047 * e)
                        } else {
                            vec3(0.088, 0.021, 0.045) * e
                        },
                        tint,
                        20.25,
                    );
                }
                mineral(m, center, up, Vec3::splat(0.065 * e), tint, 110.);
                (tint, center + Y * 0.16)
            }
        };
        if dist < 9. {
            let pulse = 0.021 + 0.013 * (c.t * 2.9 + phase).cos();
            mineral(
                m,
                anchor + Y * (0.064 * (c.t + phase).sin()),
                up,
                vec3(pulse, pulse * 1.7, pulse),
                hue,
                110.,
            );
        }
    });
}
