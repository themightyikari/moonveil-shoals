//! Survey the uncut shelf, then shape a bank beneath the planned curtain.
//! Both the chart and the collision mesh use this exact profile.
use super::super::borough;
use super::*;
use glam::{vec2, Vec2};

const BAY: f32 = 9.6;
const BACK: f32 = -8.;
// The first house foundation can lie 5.75 m inside the original wall.
const INNER: f32 = -5.45;
// Longest side in borough::shape is nine bays between corner towers.
const SAMPLES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::island) struct FortSurvey {
    pub grade: f32,
    heights: [[f32; SAMPLES]; 4],
}
impl FortSurvey {
    /// Absolute height. Front/back indices increase along X, right/left
    /// indices along Z. Each row includes the two corner towers.
    pub fn height(&self, face: u8, i: i32) -> f32 {
        self.heights[face as usize][i as usize]
    }
}

/// Called by the streets planner after districts have been installed. During
/// field construction the pure fort_bay function receives the survey directly.
pub(in crate::island) fn fort_survey(seed: u64) -> Option<FortSurvey> {
    let slot = WORLD.read().unwrap_or_else(|e| e.into_inner());
    let f = slot.as_ref().filter(|f| f.geo.seed == seed)?;
    Some(f.ramparts.as_ref()?.survey)
}

#[cfg(test)]
pub(in crate::island) fn test_fort_survey(
    grade: f32,
    sample: impl Fn(u8, i32) -> f32,
) -> FortSurvey {
    FortSurvey {
        grade,
        heights: std::array::from_fn(|face| std::array::from_fn(|i| sample(face as u8, i as i32))),
    }
}

pub(super) struct Apron {
    survey: FortSurvey,
    half: Vec2,
    // Frontage beside the gate and farms stays at street level.
    sides: [Vec<Bay>; 3],
}

#[derive(Clone, Copy)]
struct Bay {
    along: f32,
    outward: f32,
    rise: f32,
    tower: bool,
}

fn axes(d: District) -> (Vec3, Vec3) {
    let forward = [Vec3::Z, Vec3::X, -Vec3::Z, -Vec3::X][d.turn as usize];
    (Vec3::Y.cross(forward), forward)
}

// Coordinates along each side and outwards from its original wall line.
fn section(face: u8, q: Vec2, half: Vec2) -> Vec2 {
    match face {
        1 => vec2(q.y, q.x - half.x),
        2 => vec2(q.x, -q.y - half.y),
        3 => vec2(q.y, -q.x - half.x),
        _ => unreachable!(),
    }
}

impl Apron {
    pub(super) fn survey(f: &Field, d: District) -> Self {
        Self::measure(f.geo.seed, d, |p| f.sample(p.x, p.z, f.ground_end))
    }

    fn measure(seed: u64, d: District, height: impl Fn(Vec3) -> f32) -> Self {
        let (wide, deep) = borough::shape(seed, 0).walls;
        let half = vec2(wide as f32, deep as f32 * 0.5) * BAY;
        let (right, forward) = axes(d);
        let mut survey = FortSurvey {
            grade: d.p.y,
            heights: [[d.p.y; SAMPLES]; 4],
        };
        let count = |face: u8| if face % 2 == 0 { 2 * wide } else { deep };
        for face in 0..4 {
            for i in 0..=count(face) {
                let x = i as f32 * BAY - half.x;
                let z = i as f32 * BAY - half.y;
                let q = match face {
                    0 => vec2(x, half.y),
                    1 => vec2(half.x, z),
                    2 => vec2(x, -half.y),
                    _ => vec2(-half.x, z),
                };
                let p = d.p + right * q.x + forward * (BACK + q.y);
                survey.heights[face as usize][i as usize] = height(p);
            }
        }
        let sides = std::array::from_fn(|side| {
            let face = side as u8 + 1;
            (0..=count(face))
                .map(|i| {
                    let (p, rise) = borough::fort_bay(seed, &survey, face, i);
                    let q = section(face, p - vec2(0., BACK), half);
                    Bay {
                        along: q.x,
                        outward: q.y,
                        rise,
                        tower: i == 0 || i == count(face),
                    }
                })
                .collect()
        });
        Self {
            survey,
            half,
            sides,
        }
    }

    /// Distance beyond the supporting soil, finished height, and width of
    /// the transition back into the uncut hillside or seabed.
    pub(super) fn grade(&self, d: District, p: Vec3) -> (f32, f32, f32) {
        let (right, forward) = axes(d);
        let q = vec2((p - d.p).dot(right), (p - d.p).dot(forward) - BACK);
        let gate = q.y - self.half.y;
        let exit = if d.turn % 2 == 0 { d.rz } else { d.rx };
        // Compact the yard, garden plots and narrow approach separately.
        // The hillside can run up between their outside corners.
        let mut edge = (q.abs() - self.half).max(Vec2::ZERO).length_squared();
        if gate > 0. {
            for (width, reach) in [(33.25, 18.9), (2.85, exit - BACK - self.half.y)] {
                let delta = vec2(q.x.abs() - width, gate - reach).max(Vec2::ZERO);
                edge = edge.min(delta.length_squared());
            }
        }
        let mut rise = 0.;
        for (s, bays) in self.sides.iter().enumerate() {
            let uv = section(s as u8 + 1, q, self.half);
            if uv.y < INNER {
                continue;
            }
            for bay in bays {
                // Include the returns at each change of direction. A spare
                // row of vertices supports the outside of the 3.2 m deck.
                let side = if bay.tower { 5.65 } else { 2.6 };
                let end = if bay.tower { 5.65 } else { BAY * 0.5 + 2.4 };
                let dx = ((uv.x - bay.along).abs() - end).max(0.);
                let dz = (uv.y - bay.outward - side).max(0.);
                edge = edge.min(dx * dx + dz * dz);
            }
            let level = terrace(bays, uv);
            if level.abs() > f32::abs(rise) {
                rise = level;
            }
        }
        let y = d.p.y + rise;
        let ripple = (p.x * 0.12 + p.z * 0.09).sin() * 2.6 + (p.x * 0.25 - p.z * 0.17).cos() * 1.6;
        let width =
            (11. + (p.y - y).abs() * 0.92 + ripple + 3.4 * ramp(1., -1., p.y)).clamp(8., 23.5);
        (edge.sqrt(), y, width)
    }
}

fn terrace(bays: &[Bay], uv: Vec2) -> f32 {
    let i = ((uv.x - bays[0].along) / BAY).round() as usize;
    let Some(bay) = bays.get(i) else { return 0. };
    let offset = uv.x - bay.along;
    let profile = |b: &Bay| {
        // A projecting section can turn back one whole tile at its ends.
        // Keep the soil level for that 4.8 m depth plus a mesh sample.
        // Along a straight run only the stair foot (4.16 m) reaches that
        // far into the yard. Leave the adjacent approaches more gradual.
        let inside = if b.outward > 1. {
            b.outward - 5.65
        } else {
            lerp(-4.68, -2.55, ramp(1.5, 3.6, (uv.x - b.along).abs()))
        };
        b.rise * ramp(INNER, inside, uv.y)
    };
    let here = profile(bay);
    let j = if offset < 0. {
        i.checked_sub(1)
    } else {
        Some(i + 1)
    };
    let Some(next) = j.and_then(|j| bays.get(j)) else {
        return here;
    };
    // At a change of level keep the low passage clear. Place the incline
    // under the high end's stair, including the mesh sample across the seam.
    let low = here.min(profile(next));
    lerp(low, here, ramp(0.8, 2.9, BAY * 0.5 - offset.abs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn district(seed: u64, turn: u8) -> District {
        let extent = borough::shape(seed, 0).extent + Vec2::splat(4.);
        let (rx, rz) = if turn % 2 == 0 {
            (extent.x, extent.y)
        } else {
            (extent.y, extent.x)
        };
        District {
            p: vec3(31., 8., -72.),
            rx,
            rz,
            turn,
            kind: 0,
            island: 0,
        }
    }

    fn world_point(d: District, q: Vec2) -> Vec3 {
        let (right, forward) = axes(d);
        d.p + right * q.x + forward * q.y
    }

    #[test]
    fn original_contours_and_foundations_agree_in_every_rotation() {
        let mut projected = false;
        let mut stepped = false;
        let mut returned = false;
        for seed in 0..12 {
            let (wide, deep) = borough::shape(seed, 0).walls;
            for turn in 0..4 {
                let d = district(seed, turn);
                let hillside = |p: Vec3| d.p.y + (p.x - d.p.x) * 0.18 + (p.z - d.p.z) * 0.09;
                let a = Apron::measure(seed, d, hillside);
                let s = a.survey;
                let ground_at = |q| {
                    let p = world_point(d, q);
                    townsites::graded(p.with_y(hillside(p)), &[d], &[], &[], Some(&a)) - d.p.y
                };
                for face in 1..=3 {
                    let last = if face == 2 { 2 * wide } else { deep };
                    for i in 0..=last {
                        let (q, rise) = borough::fort_bay(seed, &s, face, i);
                        let normal = [Vec2::Y, Vec2::X, -Vec2::Y, -Vec2::X][face as usize];
                        let projection = section(face, q - vec2(0., BACK), a.half).y;
                        let original = world_point(d, q - normal * projection);
                        assert!((s.height(face, i) - hillside(original)).abs() < 0.001);
                        projected |= projection > 1.;
                        stepped |= rise.abs() > 0.1;
                        for side in [-1.6, 0., 1.6] {
                            let y = ground_at(q + normal * side);
                            assert!(
                                (y - rise).abs() < 0.026,
                                "{seed} {face} {i} {q:?} {y} {rise}"
                            );
                        }
                        if i == 0 || i == last {
                            continue;
                        }
                        let tangent = if face == 2 { Vec2::X } else { Vec2::Y };
                        for sign in [-1, 1] {
                            let along = tangent * sign as f32;
                            let foot = q + along * 0.56 - normal * 4.16;
                            assert!((ground_at(foot) - rise).abs() < 0.026);
                            let (next, h) = borough::fort_bay(seed, &s, face, i + sign);
                            if (next - q).dot(normal) >= -1. {
                                continue;
                            }
                            returned = true;
                            // At a bend the whole extra 3.2 m floor must be
                            // supported without soil breaking through the tile.
                            for x in [1.6, 3.2, 4.8] {
                                for z in [1.6, 3.2, 4.8] {
                                    let y = ground_at(q + along * x - normal * z);
                                    assert!(y >= rise.min(h) - 0.026 && y <= rise + 0.026,
                                        "{seed} face {face} bay {i} at {x} {z} has {y}, wants {h}..{rise}");
                                }
                            }
                        }
                    }
                }
                for plot in [
                    Vec2::ZERO,
                    vec2(0., BACK + a.half.y),
                    vec2(-29., BACK + a.half.y + 13.),
                    vec2(29., BACK + a.half.y + 13.),
                ] {
                    let (dist, y, _) = a.grade(d, world_point(d, plot));
                    assert_eq!(dist, 0.);
                    assert_eq!(y, d.p.y);
                }
            }
        }
        assert!(projected && stepped && returned);
    }

    #[test]
    fn neighbouring_aprons_merge_without_eroding_the_gate_road() {
        let d = district(405, 0);
        let a = Apron::measure(405, d, |_| -10.);
        let port = District {
            p: d.p + vec3(0., 3., d.rz + 11.5 + 22.),
            rx: 24.,
            rz: 22.,
            kind: 1,
            ..d
        };
        let sample = |z, towns: &[District]| {
            let p = world_point(d, vec2(0., d.rz + z)).with_y(-10.);
            townsites::graded(p, towns, &[], &[], Some(&a))
        };
        assert_eq!(sample(-1., &[d, port]), sample(-1., &[d]));
        assert_eq!(sample(12., &[d, port]), sample(12., &[port]));
        let left = sample(6., &[d]);
        let right = sample(6., &[port]);
        let both = sample(6., &[d, port]);
        assert!(both > left.min(right) && both < left.max(right));
        assert!((both - sample(6., &[port, d])).abs() < 0.00001);
    }

    #[test]
    fn both_ends_of_a_step_leave_the_lower_walk_clear() {
        for rises in [[0., 0.30], [0.30, 0.], [-0.30, 0.], [0., -0.30]] {
            let bays = std::array::from_fn::<_, 2, _>(|i| Bay {
                along: BAY * i as f32,
                outward: i as f32 * 3.2,
                rise: rises[i],
                tower: false,
            });
            for offset in [-0.79, 0., 0.79] {
                let y = terrace(&bays, vec2(BAY * 0.5 + offset, 2.));
                assert_eq!(y, rises[0].min(rises[1]));
            }
        }
    }
}
