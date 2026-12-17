//! The beach follows the actual waterline on the shelf. The field is built
//! once per world, after excavation, and shared by vegetation, materials
//! and the map. Inland depressions and cave floors cannot start a beach.
use super::{terrain, world, Mesh};
use crate::util::{lerp, smoothstep as ramp, vnoise2, Rng};
use glam::{vec3, Vec3};

mod deposits;

const STRAND: u64 = 0x5469646557726163;
const FAR: f32 = 28.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Swash,
    Wrack,
    Dune,
    Shingle,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Swash => "Shell shallows",
            Self::Wrack => "High tide line",
            Self::Dune => "Grass dunes",
            Self::Shingle => "Shingle cove",
        }
    }
    pub fn ink(self) -> u32 {
        match self {
            Self::Swash => 0xd7caa8,
            Self::Wrack => 0xb49061,
            Self::Dune => 0xe5d18d,
            Self::Shingle => 0x958c82,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Beach {
    pub kind: Kind,
    pub grass: f32,
    pub scrub: f32,
    // Continuous fields to avoid straight borders amid wave-washed sand.
    pub blend: f32,
    pub shingle: f32,
    wrack: f32,
    run: f32,
}

impl Beach {
    pub fn apply(self, motion: &mut [f32; 4]) {
        // -19 is the ordinary terrestrial tag. Reuse the very same
        // interpolator for shoreline weight. Keep each inland tag intact
        // where the dune grasses meet the woodland.
        let w = ramp(0.07, 0.91, self.blend);
        *motion = [
            lerp(motion[0], self.shingle, w),
            -19. - 8. * self.blend,
            lerp(motion[2], self.wrack, w),
            lerp(motion[3], self.run, w),
        ]
    }
}

#[derive(Default)]
pub(super) struct Survey {
    salt: u32,
    axis: Vec<f32>,
    // Signed centimetres to the mean waterline. Negative is underwater.
    cm: Vec<i16>,
    landings: std::sync::OnceLock<Vec<(Kind, Vec3)>>,
}

impl Survey {
    pub fn build(seed: u64, axis: Vec<f32>, heights: &[f32]) -> Self {
        let n = axis.len();
        let len = n * n;
        debug_assert_eq!(heights.len(), len);
        let mut water = vec![false; len];
        let mut seen = vec![false; len];
        let mut fringe = vec![];
        // Closed lagoons still have beaches. Require both a basin of
        // meaningful size and water below the shallowest wave trough.
        for start in 0..len {
            if seen[start] || heights[start] >= 0. || !heights[start].is_finite() {
                continue;
            }
            fringe.clear();
            fringe.push(start);
            seen[start] = true;
            let mut k = 0;
            let mut deep = false;
            let mut area = 0.;
            while k < fringe.len() {
                let id = fringe[k];
                k += 1;
                let (x, z) = (id % n, id / n);
                deep |= heights[id] < -0.74;
                if x + 1 < n && z + 1 < n {
                    area += (axis[x + 1] - axis[x]) * (axis[z + 1] - axis[z]);
                }
                for j in [
                    id.wrapping_sub(n),
                    id + n,
                    if x > 0 { id - 1 } else { len },
                    if x + 1 < n { id + 1 } else { len },
                ] {
                    if j < len && !seen[j] && heights[j] < 0. && heights[j].is_finite() {
                        seen[j] = true;
                        fringe.push(j);
                    }
                }
            }
            if deep && area > 35. {
                for &j in &fringe {
                    water[j] = true;
                }
            }
        }
        let mut d = vec![FAR; len];
        // Seed each side of a sign change at the interpolated crossing.
        // A mountain summit, a roof and the far side of a headland are
        // barriers, including when they sit at water level in a cave.
        for i in 0..len {
            let z = i / n;
            let x = i % n;
            if !water[i] {
                continue;
            }
            for (j, length) in [
                (i.wrapping_sub(n), axis[z] - axis[z.saturating_sub(1)]),
                (i + n, axis[(z + 1).min(n - 1)] - axis[z]),
                (i.wrapping_sub(1), axis[x] - axis[x.saturating_sub(1)]),
                (i + 1, axis[(x + 1).min(n - 1)] - axis[x]),
            ] {
                if length <= 0.
                    || j >= len
                    || water[j]
                    || !heights[j].is_finite()
                    || heights[j] < 0.
                {
                    continue;
                }
                let split = -heights[i] / (heights[j] - heights[i]);
                d[i] = d[i].min(length * split);
                d[j] = d[j].min(length * (1. - split));
            }
        }
        // Bidirectional chamfer transform with the true local grid widths.
        // Penalise steep sections rather than leaking through cliff backs.
        for reverse in [false, true] {
            for k in 0..len {
                let id = if reverse { len - 1 - k } else { k };
                let h = heights[id];
                if !(-2.6..5.).contains(&h) {
                    continue;
                }
                let (x, z) = (id % n, id / n);
                if x == 0 || z == 0 || x + 1 == n || z + 1 == n {
                    continue;
                }
                let dv = if reverse { 1isize } else { -1 };
                let mut best = d[id];
                for (a, b) in [(dv, 0), (0, dv), (-1, dv), (1, dv)] {
                    let px = x.wrapping_add_signed(a);
                    let pz = z.wrapping_add_signed(b);
                    let from = pz * n + px;
                    if d[from] >= best || water[from] != water[id] {
                        continue;
                    }
                    let dx = axis[x] - axis[px];
                    let dz = axis[z] - axis[pz];
                    let dy = (h - heights[from]).abs();
                    let planar = (dx * dx + dz * dz).sqrt();
                    best = best.min(d[from] + planar + 3.5 * (dy - 0.56 * planar).max(0.));
                }
                d[id] = best;
            }
        }
        let cm = d
            .into_iter()
            .zip(water)
            .map(|(v, w)| ((if w { -100. } else { 100. }) * v).round() as i16)
            .collect();
        Self {
            salt: world::mix(seed ^ STRAND) as u32,
            axis,
            cm,
            landings: Default::default(),
        }
    }
    fn distance(&self, x: f32, z: f32) -> f32 {
        let n = self.axis.len();
        if n == 0 || x.abs().max(z.abs()) >= self.axis[n - 1] {
            return FAR;
        }
        let locate = |s: f32| {
            let i = self.axis.partition_point(|v| *v < s).clamp(1, n - 1);
            (
                i - 1,
                (s - self.axis[i - 1]) / (self.axis[i] - self.axis[i - 1]),
            )
        };
        let (i, u) = locate(x);
        let (j, v) = locate(z);
        let a = i + j * n;
        let row = |id: usize| lerp(self.cm[id] as f32, self.cm[id + 1] as f32, u);
        lerp(row(a), row(a + n), v) * 0.01
    }
    fn toward_water(&self, p: Vec3) -> Vec3 {
        let d = |x, z| self.distance(p.x + x, p.z + z);
        let toward = vec3(d(-1.5, 0.) - d(1.5, 0.), 0., d(0., -1.5) - d(0., 1.5));
        if toward.length_squared() > 0.01 {
            toward.normalize()
        } else {
            Vec3::X
        }
    }
    pub fn sample(&self, p: Vec3, normal_y: f32) -> Option<Beach> {
        if !(-1.30..4.6).contains(&p.y) || normal_y < 0.46 {
            return None;
        }
        let d = self.distance(p.x, p.z);
        self.at(p, normal_y, d)
    }
    fn at(&self, p: Vec3, up: f32, d: f32) -> Option<Beach> {
        if !(-5.5..20.5).contains(&d)
            || !(0.46..=1.001).contains(&up)
            || !(-1.3..4.6).contains(&p.y)
        {
            return None;
        }
        let shoal = vnoise2(p.x * 0.031, p.z * 0.031, self.salt);
        let cut = vnoise2(p.x * 0.082, p.z * 0.082, self.salt ^ 11247);
        let weather = vnoise2(p.x * 0.21, p.z * 0.21, self.salt ^ 9099);
        let gravel = ramp(
            0.42,
            0.78,
            shoal * 0.70 + cut * 0.25 + weather * 0.05 + 0.39 * ramp(0.97, 0.65, up),
        );
        let width =
            (11. + 6. * cut + 3. * weather - 4.8 * gravel) * (0.67 + 0.33 * ramp(0.6, 0.98, up));
        let crest = 2.6 + 1.7 * cut + 0.27 * weather;
        let blend = ramp(width, width * 0.48, d)
            * ramp(crest, crest * 0.60, p.y)
            * ramp(-5.5, -1.5, d)
            * ramp(-1.3, -0.3, p.y)
            * ramp(0.46, 0.79, up);
        if blend <= 0.017 {
            return None;
        }
        // A storm casts wrack along sinuous bands, a little higher against
        // steep banks. Sand behind it remains open before the first grasses.
        let run = (0.49 * d.max(0.) / width + 0.51 * p.y.max(0.) / crest).clamp(0., 1.);
        let crest_line = 0.162 + 0.101 * weather + 0.04 * cut;
        let wrack = ramp(0.124, 0.021, (run - crest_line).abs()) * (1. - 0.61 * gravel);
        let grass = lerp(
            1.,
            ramp(0.29, 0.68, run)
                * ramp(0.37, 0.91, weather * 0.58 + cut * 0.42)
                * (0.69 - 0.42 * gravel),
            ramp(0., 0.60, blend),
        );
        let scrub = lerp(
            1.,
            ramp(0.44, 0.82, run) * (0.67 - 0.44 * gravel),
            ramp(0., 0.62, blend),
        );
        let kind = if gravel > 0.58 {
            Kind::Shingle
        } else if run < crest_line - 0.065 {
            Kind::Swash
        } else if run < crest_line + 0.094 {
            Kind::Wrack
        } else {
            Kind::Dune
        };
        Some(Beach {
            kind,
            grass,
            scrub,
            blend,
            shingle: gravel,
            wrack,
            run,
        })
    }
}
pub(super) fn sample(p: Vec3, normal_y: f32) -> Option<Beach> {
    if !(-1.30..4.6).contains(&p.y) || normal_y < 0.46 {
        return None;
    }
    terrain::littoral().sample(p, normal_y)
}
pub(super) fn toward_water(p: Vec3) -> Vec3 {
    terrain::littoral().toward_water(p)
}
pub(super) fn stops() -> Vec<(Kind, Vec3)> {
    terrain::littoral().landings().to_vec()
}
impl Survey {
    pub fn landings(&self) -> &[(Kind, Vec3)] {
        self.landings.get_or_init(|| {
            let start = std::time::Instant::now();
            let options = select_stops(self);
            let mut count = [0usize; 4];
            for (k, _) in &options {
                count[*k as usize] += 1
            }
            eprintln!(
                "Beach landings [swash, wrack, dune, shingle] {count:?} in {:.3}s",
                start.elapsed().as_secs_f32()
            );
            options
        })
    }
}
fn select_stops(survey: &Survey) -> Vec<(Kind, Vec3)> {
    let seed = world::active().seed;
    let n = survey.axis.len();
    let mut shortlist: [Vec<(f32, Vec3)>; 4] = std::array::from_fn(|_| vec![]);
    let kinds = [Kind::Swash, Kind::Wrack, Kind::Dune, Kind::Shingle];
    for (i, &cm) in survey.cm.iter().enumerate() {
        // Use a deterministic, thinned survey, retaining more of the thin
        // swash line. This has no effect on ecology or surface geometry.
        if !(15..=1380).contains(&cm)
            || (world::mix(i as u64 ^ survey.salt as u64) & if cm < 190 { 1 } else { 3 }) != 0
        {
            continue;
        }
        let x = survey.axis[i % n];
        let z = survey.axis[i / n];
        let (p, normal) = terrain::bed_contact(x, z);
        if p.y < 0.20
            || normal.y < 0.878
            || (p.y - terrain::floor(x, z)).abs() > 0.035
            || terrain::in_temple(p)
        {
            continue;
        }
        let Some(site) = survey.sample(p, normal.y) else {
            continue;
        };
        if site.blend < 0.37 {
            continue;
        }
        let weight = match site.kind {
            Kind::Dune => 1. - (site.run - 0.49).abs() * 2.,
            Kind::Wrack => site.wrack,
            Kind::Swash => 1. - (p.y - 0.33).abs() * 2.,
            Kind::Shingle => site.shingle - (p.y - 0.79).abs() * 0.21,
        };
        // Favour a continuous strand on a walkable island. Offshore bars
        // remain available on subsequent jumps. Probe both directions
        // along the actual tide contour as well as the rise up the dune.
        let forward = survey.toward_water(p);
        let along = forward.cross(Vec3::Y);
        let on_island = super::atoll::near(seed, x, z).is_some();
        let mut score = weight + site.blend * 0.66 + normal.y * 3.7;
        if on_island {
            score += 1.27;
        }
        let mut room = [0.0_f32; 2];
        for (index, sign) in [-1., 1.].into_iter().enumerate() {
            for reach in [2.5, 5., 9., 14.] {
                let q = p + along * (sign * reach);
                let y = terrain::rock_top(q.x, q.z);
                if y > p.y + 1.12 || y < -0.31 {
                    break;
                }
                room[index] += 0.21;
            }
        }
        let inland = p - forward * 4.8;
        let rise = terrain::rock_top(inland.x, inland.z) - p.y;
        score += room[0]
            + room[1]
            + room[0].min(room[1]) * 1.3
            + ramp(2.7, 1.0, rise) * ramp(-0.4, 0.8, rise) * 0.54;
        shortlist[site.kind as usize].push((score, p));
    }
    let mut result: [Vec<Vec3>; 4] = Default::default();
    for (pool, chosen) in shortlist.iter_mut().zip(&mut result) {
        pool.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(_, p) in pool.iter() {
            if chosen.iter().any(|&q| p.distance_squared(q) < 14. * 14.) {
                continue;
            }
            let forward = survey.toward_water(p);
            let along = forward.cross(Vec3::Y);
            // Test a walk to the water, and a shoulder on either side.
            let clear = [forward * 1.1, -forward * 1.1, along * 1.3, -along * 1.3]
                .into_iter()
                .all(|v| {
                    let q = p + v;
                    (terrain::rock_top(q.x, q.z) - p.y).abs() < 0.73
                });
            if !clear || !terrain::safe(p + Vec3::Y * 1.62) {
                continue;
            }
            let seaward = p + forward * (survey.distance(p.x, p.z) + 2.1);
            if terrain::rock_top(seaward.x, seaward.z) > 0.0 {
                continue;
            }
            chosen.push(p);
            if chosen.len() >= 12 {
                break;
            }
        }
    }
    alternate_strands(result, kinds)
}

// At one cove the wash, the drift line and the first grasses can all fit
// within a few metres. Retain the best landing of each kind, but give
// neighbouring stretches a turn before returning to that same cove.
fn alternate_strands(mut result: [Vec<Vec3>; 4], kinds: [Kind; 4]) -> Vec<(Kind, Vec3)> {
    let mut out: Vec<(Kind, Vec3)> = vec![];
    for i in 0..12 {
        for (k, points) in kinds.iter().zip(&mut result) {
            if i >= points.len() {
                continue;
            }
            for radius in [48., 32., 16., 0.] {
                let pick = points[i..].iter().position(|p| {
                    out.iter()
                        .rev()
                        .take(3)
                        .all(|(_, q)| p.distance_squared(*q) >= radius * radius)
                });
                if let Some(offset) = pick {
                    // A stable rotation preserves both the order and the
                    // ranking of every candidate we postponed.
                    points[i..=i + offset].rotate_right(1);
                    break;
                }
            }
            out.push((*k, points[i]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn landings_take_turns_across_coves_and_preserve_all_candidates() {
        let kinds = [Kind::Swash, Kind::Wrack, Kind::Dune, Kind::Shingle];
        let pools: [Vec<Vec3>; 4] =
            std::array::from_fn(|k| (0..5).map(|i| vec3(80. * i as f32, 1., k as f32)).collect());
        let visits = alternate_strands(pools.clone(), kinds);
        assert_eq!(visits, alternate_strands(pools.clone(), kinds));
        assert_eq!(visits.len(), 20);
        for (i, (k, p)) in visits.iter().enumerate() {
            assert_eq!(*k, kinds[i % 4]);
            assert!(pools[i % 4].contains(p));
            assert!(!visits[..i].iter().any(|(_, q)| q == p));
            if i < 8 {
                assert!(visits[i.saturating_sub(3)..i]
                    .iter()
                    .all(|(_, q)| p.distance(*q) >= 48.));
            }
        }
    }
    fn shore(f: impl Fn(f32, f32) -> f32) -> Survey {
        let axis: Vec<_> = (-32..=32).map(|x| x as f32).collect();
        let mut heights = vec![];
        for &z in &axis {
            for &x in &axis {
                heights.push(f(x, z))
            }
        }
        Survey::build(38, axis, &heights)
    }
    #[test]
    fn a_closed_lagoon_can_support_a_beach_but_a_puddle_cannot() {
        let pool = shore(|x, z| if x.hypot(z) < 1.8 { -1. } else { 0.47 });
        assert!(pool.sample(vec3(2., 0.47, 0.), 1.).is_none());
        let lagoon = shore(|x, z| if x.hypot(z) < 7. { -1. } else { 0.47 });
        let p = vec3(8., 0.47, 0.);
        let beach = lagoon.sample(p, 1.).unwrap();
        assert!(beach.grass < 0.03 && beach.scrub < 0.03);
        assert!(lagoon.toward_water(p).x < -0.65);
        assert!(lagoon.sample(vec3(29., 0.47, 0.), 1.).is_none());
        assert!(lagoon.sample(p, 0.01).is_none());
    }
    #[test]
    fn beach_stops_at_barriers_and_does_not_follow_low_inland_ground() {
        let basin = shore(|x, _| {
            if x < 0. {
                -1.3
            } else if x == 3. {
                f32::INFINITY
            } else {
                0.42
            }
        });
        assert!(basin.sample(vec3(1., 0.42, 0.), 0.91).is_some());
        assert!(basin.sample(vec3(4., 0.42, 0.), 1.).is_none());
        assert!(basin.sample(vec3(1., 5., 0.), 1.).is_none());
    }
    #[test]
    fn continuous_wash_recedes_into_grass_and_has_valid_tags() {
        let shelf = shore(|x, _| x * 0.24);
        let mut visited = [0; 4];
        for z in -29..30 {
            for x in 1..18 {
                let p = vec3(x as f32, x as f32 * 0.24, z as f32);
                if let Some(beach) = shelf.sample(p, 0.99) {
                    assert!((0. ..=1.).contains(&beach.grass));
                    assert!((0. ..=1.).contains(&beach.scrub));
                    let mut tags = [0., -19., 0., 1.];
                    beach.apply(&mut tags);
                    assert!((-27. ..-19.).contains(&tags[1]));
                    visited[beach.kind as usize] += 1;
                }
            }
        }
        assert!(
            visited[0] > 0 && visited[1] > 0 && visited[2] > 0,
            "{visited:?}"
        );
    }
}
