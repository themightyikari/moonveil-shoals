//! Scenic fish travel in small bands at multiple heights in both harbours.
//! Place them against the baked cove rather than trusting the old screen-space
//! ellipses. Once an orbit is chosen the GPU can evaluate it at any time.
use super::*;
use glam::{vec2, vec3, Vec2};

#[derive(Clone, Copy)]
pub(super) enum Livery {
    Copper,
    Blue,
    Lilac,
    Glass,
    Amber,
}
use Livery::*;

#[derive(Clone, Copy)]
pub(super) struct Pod {
    pub count: usize,
    origin: Vec3,
    radius: Vec2,
    pub size: f32,
    pub coat: Livery,
}
const fn band(count: usize, p: [f32; 3], x: f32, z: f32, size: f32, coat: Livery) -> Pod {
    Pod {
        count,
        origin: Vec3::new(p[0], p[1], p[2]),
        radius: Vec2::new(x, z),
        size,
        coat,
    }
}

pub(super) const PODS: &[Pod] = &[
    // Pearl Court. Leave the pearl visible between a low ribbon and a high crossing.
    band(7, [-2.1, -2.46, -1.3], 3.1, 1.18, 0.31, Amber),
    band(10, [3.3, -1.23, -5.1], 3.6, 1.69, 0.38, Blue),
    band(17, [-3.6, 2.94, -8.7], 6.4, 2.3, 0.45, Glass),
    // Violet Garden. Cross the line of sight at two distances.
    band(8, [-11.3, -1.23, 7.3], 1.6, 3.2, 0.33, Copper),
    band(9, [-14.2, 1.44, 4.3], 1.5, 4.1, 0.42, Glass),
    band(10, [-9.2, -0.91, -3.6], 2.2, 3.6, 0.37, Lilac),
    // Moon Arch. A band in front, another threading the opening, one on the far side.
    band(8, [10.9, -0.61, -11.9], 2.9, 1.23, 0.34, Amber),
    band(7, [10.6, -1.01, -17.7], 0.51, 3.3, 0.28, Glass),
    band(6, [11.1, -0.84, -23.9], 2.8, 1.2, 0.33, Lilac),
    band(8, [14.5, 1.42, -16.3], 1.6, 3.7, 0.38, Blue),
    // Keep the lower brass fittings and upper rigging in separate streams.
    band(7, [-4.3, -1.34, -16.8], 2.2, 1.3, 0.33, Copper),
    band(10, [2.95, 1.6, -18.7], 2.2, 3.1, 0.38, Blue),
    band(9, [-9.8, 0.35, -21.6], 1.8, 3.9, 0.41, Glass),
    band(10, [-10.1, 2.34, -13.4], 4.6, 1.8, 0.41, Amber),
    // Far Side and reverse view across the ship.
    band(8, [6.7, 0.38, -27.3], 3.4, 1.45, 0.36, Copper),
    band(17, [-1.4, 3.05, -29.8], 6.9, 2.3, 0.44, Glass),
    band(13, [-9.4, 1.34, -31.6], 4.7, 1.94, 0.4, Lilac),
    band(10, [12.8, 1.58, -30.8], 1.9, 3.9, 0.41, Blue),
    // Nacre Garden, the flanks of the home view and the east passage.
    band(8, [2.85, -1.26, 15.57], 3.5, 1.2, 0.32, Lilac),
    band(7, [-3.9, 1.2, 14.97], 3.1, 1.47, 0.37, Amber),
    band(7, [-9.5, -0.54, 13.37], 2.3, 1.84, 0.31, Blue),
    band(8, [9.2, 1.41, 11.1], 2.1, 3.5, 0.36, Copper),
    band(7, [9.65, -0.66, 2.83], 2.6, 1.41, 0.32, Glass),
    band(9, [13.6, 1.36, -4.6], 1.6, 4.04, 0.39, Amber),
    // From the old Far Side through the channel. Lanes run both along
    // and across the swim so there is life in either direction of travel.
    band(9, [8.8, -0.78, -36.4], 1.35, 4.3, 0.33, Blue),
    band(8, [-1.7, 1.77, -39.3], 5.23, 1.78, 0.39, Glass),
    // Low gold above the survey disc, an upper terrace of opaline blue.
    band(6, [5.6, -2.12, -44.5], 2.6, 1.13, 0.28, Amber),
    band(8, [11.7, 0.93, -46.9], 1.74, 3.92, 0.36, Blue),
    // The court. Skirt the chin and shoulders rather than swimming across
    // the eyes. Leave the lobster visible under the small copper band.
    band(7, [-4.1, -1.84, -51.3], 2.54, 0.81, 0.31, Lilac),
    band(6, [4.48, -2.04, -52.8], 2.14, 0.97, 0.28, Copper),
    band(12, [0.38, 2.48, -54.5], 6.3, 1.64, 0.41, Glass),
    // Jade Passage. Thread the tunnel in a narrow file, the far side
    // opens up into broad horizontal sweeps above the low rubble.
    band(7, [-11., -1.34, -61.], 0.51, 3.95, 0.29, Amber),
    band(8, [-9.34, 0.5, -65.9], 3.69, 1.12, 0.36, Blue),
    band(8, [-10.46, 1.01, -48.8], 1.47, 4.27, 0.37, Copper),
    // Harbour. One group at the oars, another high over the keel, and
    // smaller shoals behind the ship for a swimmer returning from astern.
    band(7, [3.5, -2.52, -66.91], 3.42, 1.14, 0.34, Copper),
    band(9, [11.8, 0.14, -62.47], 1.57, 4.16, 0.4, Glass),
    band(11, [1.74, 1.91, -72.9], 5.92, 1.85, 0.44, Blue),
    band(7, [-7.1, -1.44, -74.], 2.8, 1.45, 0.31, Amber),
    band(7, [8.53, -0.36, -77.8], 3.51, 1.34, 0.32, Lilac),
    // Lantern Run and the three levels of the forest, from the tidepool to the crown.
    band(10, [-11.5, -0.9, -81.], 1.04, 4.32, 0.32, Blue),
    band(13, [-10.8, 1.83, -85.], 1.67, 2.9, 0.37, Glass),
    band(9, [-11.4, 0.65, -91.7], 1.04, 3.9, 0.36, Copper),
    band(12, [1.7, 1.89, -95.8], 4.2, 1.3, 0.41, Lilac),
    band(7, [-3.8, -1.37, -102.], 2.2, 1.8, 0.26, Amber),
    band(9, [2.65, -2.03, -104.6], 2.01, 1.2, 0.27, Blue),
    band(14, [-0.22, 2.33, -107.6], 4.63, 1.6, 0.37, Glass),
    band(8, [-11.7, 0.77, -110.], 0.93, 4.4, 0.34, Copper),
    band(9, [0., -0.55, -114.], 0.78, 3.4, 0.3, Lilac),
    band(8, [4.9, -1.67, -119.4], 2.1, 1.6, 0.31, Amber),
    band(9, [-3.3, 0.12, -121.], 3.81, 1.24, 0.38, Blue),
    band(15, [1.28, 2.24, -126.8], 6.9, 2.8, 0.4, Glass),
    band(9, [-3.2, -1.26, -132.], 3.1, 1.3, 0.31, Copper),
    // Mid-Pacific. Small reef fish turn toward the coral, larger ranks
    // of silver bodies stay high over the wreck and at the crater edge.
    band(9, [-11.45, -0.63, -136.7], 0.96, 4.14, 0.34, Glass),
    band(11, [-10.97, 0.85, -144.], 1.32, 3.86, 0.33, Amber),
    band(14, [0., 2.12, -149.5], 5.15, 1.32, 0.42, Blue),
    band(9, [2.4, -0.86, -156.], 2.12, 1.43, 0.31, Amber),
    band(6, [-2.56, -1.13, -158.4], 1.64, 0.79, 0.27, Lilac),
    band(7, [3.82, -2.21, -161.], 1.89, 1.24, 0.28, Copper),
    band(14, [-1.3, 1.35, -164.], 4.8, 1.3, 0.38, Glass),
    band(11, [-11.5, 0.6, -166.], 0.83, 3.81, 0.33, Blue),
    band(9, [-3.12, -1.29, -169.], 2.52, 1.2, 0.32, Amber),
    band(12, [4., -0.62, -171.9], 2.88, 1.28, 0.33, Blue),
    band(17, [2., 2.15, -178.], 6.4, 2.04, 0.43, Glass),
    band(8, [-11.5, -1.43, -181.], 1.22, 3.17, 0.39, Copper),
    band(8, [5.12, -1.44, -186.], 3.17, 1.18, 0.31, Lilac),
    band(15, [0., -2.8, -191.], 4.71, 0.77, 0.36, Glass),
    // Through the caldera, sunlight returns and the silver line breaks
    // into small groups around the stilt roots, day beds and canoe.
    band(15, [0., 0.4, -198.], 5.48, 1.35, 0.42, Glass),
    band(10, [-2., -2.6, -204.], 2.91, 2.24, 0.34, Blue),
    band(12, [1.2, 1.7, -210.], 4.41, 1.76, 0.32, Amber),
    band(9, [1.4, -0.86, -216.], 1.68, 2.69, 0.28, Lilac),
    band(9, [-1.5, 0.93, -221.5], 2.2, 1.35, 0.26, Copper),
    band(8, [-3.7, -0.88, -226.7], 1.37, 1.57, 0.28, Amber),
    band(11, [2.4, 1.11, -230.], 2.2, 1.61, 0.32, Blue),
    band(8, [3.6, -1.87, -232.7], 1.82, 1.23, 0.28, Lilac),
    band(7, [-2.82, -1.31, -234.2], 1.54, 1.67, 0.27, Blue),
    band(14, [0., 1.81, -237.], 4.37, 1.42, 0.33, Glass),
    band(7, [1.64, -1.28, -240.5], 2.16, 1.21, 0.28, Amber),
    band(10, [10., 0.15, -242.], 1.26, 2.3, 0.29, Copper),
    band(8, [-4.45, 0.86, -245.8], 2.22, 1.36, 0.3, Blue),
    band(9, [10.1, 1.52, -250.5], 1.97, 2.26, 0.34, Amber),
    band(9, [1.6, -0.63, -256.7], 2.3, 1.37, 0.32, Lilac),
    band(13, [-1.86, 1.36, -260.3], 4.37, 1.42, 0.34, Glass),
    // Ember. Silver flashes in the strait thin out over the volcanic flats.
    band(12, [0., -0.58, -268.], 2.26, 1.38, 0.33, Blue),
    band(15, [1.3, 1.76, -275.], 3.57, 1.68, 0.37, Glass),
    band(9, [-1., -0.68, -280.], 1.65, 1.5, 0.31, Amber),
    band(8, [-2., -1.34, -285.], 2.02, 2.19, 0.33, Copper),
    band(14, [0.2, 1.93, -293.], 4.1, 1.78, 0.32, Glass),
    band(8, [-1.56, -0.98, -299.], 1.31, 1.87, 0.26, Blue),
    band(9, [2.6, 0.29, -303.], 2.4, 1.74, 0.28, Amber),
    band(6, [-2.7, -1.16, -306.], 1.16, 1.24, 0.27, Lilac),
    band(8, [3.45, -2.34, -308.7], 1.65, 1.01, 0.28, Copper),
    band(16, [0., 2.12, -312.], 4.27, 1.46, 0.38, Glass),
    band(9, [-12.5, -0.46, -313.], 1.32, 2.58, 0.3, Amber),
    band(7, [2., -0.87, -316.], 2.27, 1.55, 0.34, Blue),
    band(8, [5.2, 1.5, -318.2], 1.31, 1.48, 0.27, Copper),
    band(9, [-2.6, -1.2, -322.], 2.41, 1.6, 0.32, Amber),
    band(13, [1., 1.53, -328.], 4.37, 1.3, 0.36, Glass),
    band(8, [-12.2, -1., -329.4], 1.19, 3., 0.28, Blue),
    band(8, [-2.18, -1.37, -337.], 2.48, 1.07, 0.32, Lilac),
    // Cold-water bands catch the last orange light at the gateway.
    band(10, [-12., -0.58, -342.], 1.26, 2.1, 0.29, Amber),
    band(14, [-12., 1.21, -348.], 1.54, 1.7, 0.31, Glass),
    band(8, [-11.5, -1.12, -355.], 1.43, 2.46, 0.33, Lilac),
    band(11, [-12., -0.38, -362.], 1.26, 1.96, 0.29, Blue),
    band(9, [-12., -1.12, -369.], 1.15, 1.6, 0.31, Lilac),
    band(12, [-10.8, 1.38, -376.], 1.6, 1.31, 0.37, Glass),
    band(8, [-6.1, -1.16, -377.], 1.53, 1.3, 0.26, Blue),
    band(10, [1.34, 0.82, -382.8], 2.19, 1.16, 0.28, Lilac),
    band(7, [-2.1, -1.76, -386.], 1.33, 1.21, 0.24, Blue),
    band(8, [3.8, -2.22, -387.8], 1.43, 1.07, 0.27, Glass),
    band(17, [0., 2.54, -390.], 4.75, 2.03, 0.39, Glass),
    band(11, [4.12, 0.63, -394.], 1.71, 1.53, 0.33, Blue),
    band(8, [-1.13, -1.61, -397.], 2.18, 1.81, 0.28, Lilac),
    band(12, [1.72, 1.07, -403.], 3.63, 1.79, 0.34, Glass),
    band(9, [-3.28, -1.31, -405.], 1.46, 1.34, 0.23, Blue),
    band(9, [-12., -1.33, -411.], 1.27, 2.2, 0.32, Lilac),
    band(13, [1.3, 1.64, -414.], 3.61, 1.62, 0.31, Blue),
    band(9, [3., -1.42, -419.], 2.26, 1.12, 0.25, Glass),
];

#[derive(Clone, Copy)]
struct Route {
    center: Vec3,
    span: Vec2,
}
impl Route {
    // Grid spacing is 0.2m. Sample the lateral and vertical extents of the
    // formation, including the diver sidestep. The clearance map itself
    // includes the eye radius, vegetation movement, mast, flags and hull.
    fn fits(self, circle: &[Vec2], clear: &impl Fn(Vec3) -> bool) -> bool {
        for &unit in circle {
            let q = unit * self.span;
            let mid = self.center + vec3(q.x, 0., q.y);
            let outward = (unit / self.span).normalize();
            let side = self.span.min_element().min(1.) * 0.54 * vec3(outward.x, 0., outward.y);
            for off in [Vec3::ZERO, side, -side] {
                for y in [0., 0.37, -0.37, 0.74, -0.74] {
                    if !clear(mid + off + y * Vec3::Y) {
                        return false;
                    }
                }
            }
        }
        true
    }
    fn rig(self, id: usize, along: f32, height: f32, size: f32) -> [f32; 4] {
        let pod = PODS[id];
        let half_width =
            (pod.count as f32 * pod.size * 0.64 / (self.span.x + self.span.y)).clamp(0.54, 1.72);
        let angle = (id as f32 * 2.399963 + along * half_width).rem_euclid(TAU);
        // SCHOOL alone stores a 24-bit integer in a positive float word.
        // Phase [9 bits], x and z radii [5 each], size [4], direction [1].
        // The vertex position retains the original normalized model coordinates.
        let phase = (angle * (512. / TAU)).round() as u32 & 511;
        let scale = ((size - 0.22) * 50.).round().clamp(0., 15.) as u32;
        let bits = phase
            | ((self.span.x * 4.) as u32) << 9
            | ((self.span.y * 4.) as u32) << 14
            | scale << 19
            | ((id as u32 & 1) << 23);
        [
            self.center.x,
            self.center.y + height,
            self.center.z,
            bits as f32,
        ]
    }
}

fn lanes(clear: impl Fn(Vec3) -> bool) -> Vec<Option<Route>> {
    let circle: Vec<_> = (0..192)
        .map(|i| {
            let (s, c) = (i as f32 * TAU / 192.).sin_cos();
            vec2(s, c)
        })
        .collect();
    // Keep each group near its own landmark. Try modest shifts and tighter
    // turns before climbing above a ledge. Never put a rejected band at home.
    let mut search = Vec::new();
    for factor in [1., 0.83, 0.67, 0.51] {
        for lift in [
            0., 0.55, -0.55, 1.1, -1.1, 1.65, 2.2, 2.75, 3.3, 3.85, 4.4, 4.95, 5.5,
        ] {
            for (x, z) in [
                (0., 0.),
                (1., 0.),
                (-1., 0.),
                (0., 1.),
                (0., -1.),
                (2., 0.),
                (-2., 0.),
                (0., 2.),
                (0., -2.),
            ] {
                let shift = vec3(x, lift, z);
                search.push((shift.length_squared() + 6. * (1. - factor), shift, factor));
            }
        }
    }
    search.sort_by(|a, b| a.0.total_cmp(&b.0));
    PODS.iter()
        .map(|pod| {
            search.iter().find_map(|&(_, shift, k)| {
                let span = (pod.radius * k * 4.)
                    .round()
                    .clamp(Vec2::splat(2.), Vec2::splat(31.))
                    * 0.25;
                let r = Route {
                    center: pod.origin + shift,
                    span,
                };
                r.fits(&circle, &clear).then_some(r)
            })
        })
        .collect()
}

impl Scenery {
    pub(crate) fn place_shoals(&mut self, clear: impl Fn(Vec3) -> bool) {
        let routes = lanes(clear);
        #[cfg(test)]
        {
            let rejected: Vec<_> = routes
                .iter()
                .enumerate()
                .filter(|(_, r)| r.is_none())
                .map(|(i, _)| (i, PODS[i].origin))
                .collect();
            assert!(rejected.is_empty(), "Obstructed shoals: {rejected:?}");
        }
        for v in &mut self.verts {
            if v.col[3] != SCHOOL {
                continue;
            }
            let [group, along, height, size] = v.sway;
            let id = group as usize;
            v.sway = routes[id].map_or([0.; 4], |r| r.rig(id, along, height, size));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scenic_fish_sweep_the_real_cove() {
        let mut scene = crate::scene::env::build(7);
        let dive = crate::dive::Dive::new(&scene);
        scene.place_shoals(|p| dive.fish_clear(p));
        let mut groups = std::collections::HashSet::new();
        for v in scene.verts.iter().filter(|v| v.col[3] == SCHOOL) {
            let [x, y, z, bits] = v.sway;
            assert!(bits > 0. && bits < 16777216. && bits.fract() == 0.);
            assert!(Vec3::from(v.pos).length() < 0.75);
            if !groups.insert((x.to_bits(), y.to_bits(), z.to_bits(), bits as u32)) {
                continue;
            }
            let span = vec2(
                ((bits as u32 >> 9) & 31) as f32,
                ((bits as u32 >> 14) & 31) as f32,
            ) * 0.25;
            for j in 0..192 {
                let angle = TAU * j as f32 / 192.;
                let p = vec3(
                    x + span.x * angle.sin(),
                    y + 0.13 * (2. * angle + x * 0.57).sin(),
                    z + span.y * angle.cos(),
                );
                assert!(
                    dive.fish_clear(p),
                    "decorative fish outside navigable water at {p:?}"
                );
            }
        }
        assert_eq!(groups.len(), PODS.iter().map(|p| p.count).sum::<usize>());
        assert_eq!(groups.len(), 1133);
        let harbour = groups
            .iter()
            .filter(|g| (-79.5..-34.).contains(&f32::from_bits(g.2)))
            .count();
        let forest = groups
            .iter()
            .filter(|g| (-134.0..-79.5).contains(&f32::from_bits(g.2)))
            .count();
        assert_eq!(forest, 132);
        assert_eq!(
            groups
                .iter()
                .filter(|g| (-195.0..-134.0).contains(&f32::from_bits(g.2)))
                .count(),
            150
        );
        assert_eq!(harbour, 120);
        assert_eq!(
            groups
                .iter()
                .filter(|g| (-265.0..-195.0).contains(&f32::from_bits(g.2)))
                .count(),
            159
        );
        assert_eq!(
            groups
                .iter()
                .filter(|g| f32::from_bits(g.2) < -340.)
                .count(),
            185
        );
        assert_eq!(
            groups
                .iter()
                .filter(|g| (-340.0..-265.0).contains(&f32::from_bits(g.2)))
                .count(),
            167
        );
    }
}
