//! Shared settlement, measured on the wet substrate in world space.
//! Nursery colonies and their descendants must agree even when the two
//! sides of a ridge arrive on different workers at different resolutions.
use super::super::habitat::Sample;
use super::*;
use crate::util::{smoothstep as ramp, vnoise2};

#[derive(Copy, Clone)]
pub(crate) struct Grove {
    /// Short groundcover survives at the margins longer than canopy.
    pub cover: f32,
    pub canopy: f32,
    /// Cohorts tend toward the same growth form, age and pigment.
    pub family: f32,
    pub age: f32,
    pub tone: usize,
    pub glow: f32,
    pub flow: f32,
    pub(super) stand: forest::Stand,
}

impl Grove {
    pub(in crate::island) fn clearing(&self) -> f32 {
        self.stand.sun
    }
}

// A seed-wide map shared by canopy, substrate and the fine plant layer.
// Warp the current into ribbons, then cut lobes and channels through it.
// Heights enter continuously, so growth follows shelves around a cliff.
pub(crate) fn settlement(seed: u64, p: Vec3) -> f32 {
    let salt = world::mix(seed ^ 0x6e757273657279) as u32;
    let x = p.x * 0.738 - p.z * 0.675 + p.y * 0.29;
    let z = p.z * 0.738 + p.x * 0.675 + p.y * 0.51;
    let u = x + 12. * (vnoise2(x / 28., z / 12., salt) - 0.5);
    let v = z + 7. * (vnoise2(x / 19., z / 10., salt ^ 61) - 0.5);
    let swale = vnoise2(u / 31., v / 14., salt ^ 329);
    let ridge = vnoise2((u + 0.49 * v) / 12., (v - 0.26 * u) / 5.7, salt ^ 557);
    let lobe = vnoise2(u / 4.8, v / 3.15, salt ^ 9003);
    let tide = 0.43 * swale + 0.39 * ridge + 0.18 * lobe;
    ramp(0.34, 0.642, tide)
}

#[test]
fn nursery_map_has_open_reaches_and_thick_banks() {
    for seed in [405, 2036, 693417] {
        let mut open = 0;
        let mut dense = 0;
        for i in -80..80 {
            for j in -80..80 {
                let p = Vec3::new(i as f32 * 1.5, -15., j as f32 * 1.5);
                let a = settlement(seed, p);
                open += usize::from(a < 0.18);
                dense += usize::from(a > 0.82);
                assert!((a - settlement(seed, p + Vec3::X * 0.002)).abs() < 0.01);
            }
        }
        assert!(open > 3000 && dense > 3000, "{seed}: {open}/{dense}");
    }
}

pub(crate) fn grove(seed: u64, p: Vec3, normal: Vec3, s: &Sample) -> Grove {
    let salt = world::mix(seed ^ forest::CURRENT) as u32;
    let noise = |u: f32, v: f32, k: u32| vnoise2(u, v, salt ^ k);
    // Cross-strike and along-strike coordinates. Use height in both axes
    // so that walls carry layered bands rather than stretched floor texels.
    let x = 0.829 * p.x + 0.56 * p.z + 0.27 * p.y;
    let z = 0.829 * p.z - 0.56 * p.x - 0.49 * p.y;
    let x = x
        + 16. * (noise(x * 0.032, z * 0.056, 0x731) - 0.5)
        + 4. * (noise(x * 0.165, z * 0.16, 0x1a3) - 0.5);
    let z = z
        + 11. * (noise(x * 0.061, z * 0.037, 0x354) - 0.5)
        + 3. * (noise(x * 0.131, z * 0.21, 0x59a) - 0.5);
    let wall = 1. - normal.y.clamp(0., 1.);
    let light = s.light;
    let current = s.current;
    let hard = s.substrate;
    // Exposed carbonate fingers alternate with drowned sandy troughs.
    // High flow scours the gaps, while a ledge shelters the roots.
    let shelf = noise(x / 28., z / 17., 0x11d);
    let ridge = noise(x / 10.2, z / 6.1, 0x6a9);
    let knots = noise(x / 3.4, z / 2.9, 0x159);
    let speck = noise(x * 0.79, z * 0.88, 0xbb);
    let stream = (noise(x / 39., z / 21., 0xd3b) - 0.495).abs();
    let scour = (1. - ramp(0.028, 0.091, stream)) * (1. - 0.69 * wall) * (0.675 + 0.27 * current);
    let province = 0.29 * shelf + 0.40 * ridge + 0.22 * knots + 0.09 * speck;
    let hold =
        0.132 * (hard - 0.5) + 0.076 * (s.shelter - 0.5) - 0.045 * (current - 0.45) + 0.051 * wall;
    let fertility = province + hold + 0.038 * s.volcanic - 0.30 * scour;
    let edge = ramp(0.398, 0.588, fertility);
    let cover = ramp(0.407, 0.585, fertility + 0.13 * (speck - 0.5));
    let canopy = ramp(0.412, 0.627, fertility) * ramp(0.007, 0.083, stream + wall * 0.058);
    let lineage = noise(x / 14., z / 9., 0xace);
    let family = (lineage * 0.85 + knots * 0.15).clamp(0., 0.999);
    let pigment = noise(x / 11., z / 7.9, 0x333);
    let age = (noise(x / 16.7, z / 8.6, 0x7a9) * 0.51 + ridge * 0.27 + edge * 0.22).clamp(0., 1.);
    let glow = (0.38 + 0.49 * noise(x * 0.34, z * 0.29, 0xfa2) + 0.26 * (1. - light) + 0.19 * edge)
        .min(1.09);
    let mut grove = Grove {
        cover,
        canopy,
        age,
        family,
        glow,
        tone: if pigment < 0.36 {
            0
        } else if pigment < 0.62 {
            1
        } else {
            2
        },
        flow: -0.54 + 2.36 * (shelf - 0.5) + 0.81 * (current - 0.45),
        stand: forest::Stand::default(),
    };
    if (-29.0..-0.31).contains(&p.y) && s.weights[1] > 0.16 {
        // Let only the densest passages become bare sand. Young colonies
        // return along the edges well before large tables can take hold.
        let tidal = crate::island::lagoon::sample(seed, p);
        let influence =
            ramp(0.16, 0.76, s.weights[1]) * ramp(-29., -15., p.y) * ramp(0.19, 0.79, normal.y);
        let scour = tidal.channel.max(tidal.beach) * (0.67 + normal.y * 0.33);
        let nurseries =
            (0.16 * tidal.shoal + 0.84 * tidal.garden) * (0.54 + 0.82 * ridge) + 0.12 * knots;
        let bed = ramp(0.19, 0.86, nurseries) * (1. - 0.97 * scour);
        let fringe = ramp(0.09, 0.71, nurseries + 0.21 * (speck - 0.5)) * (1. - 0.88 * scour);
        let age = (0.12 + 0.60 * age + 0.32 * bed + 0.13 * (shelf - 0.41)).clamp(0., 1.);
        grove.canopy += influence * (bed - grove.canopy);
        grove.cover += influence * (fringe - grove.cover);
        grove.age += influence * (age - grove.age);
        let angle = tidal.flow.z.atan2(tidal.flow.x);
        let d = angle - grove.flow;
        grove.flow += influence * (d.sin().atan2(d.cos()) + 0.48 * (knots - 0.5));
        grove.glow += influence * (0.16 * bed - 0.07 * scour);
    }
    if p.y < -1.9 && s.weights[4] > 0.075 {
        // In the Pacific the current carries the fine sand into broad aprons.
        // The large crowns take the exposed summit. Keep a lower fringe of
        // young colonies further down the same ridges and along the scarp.
        let bank = crate::island::pacific::sample(seed, p);
        let edge = ramp(0.075, 0.58, s.weights[4]) * bank.reef;
        let sand = ramp(0.12, 0.72, bank.sand) * ramp(0.34, 0.95, normal.y);
        let shelf = bank.tower.max(bank.drop * (0.32 + 0.68 * wall));
        let bed = (0.55 * ridge + 0.28 * knots + 0.17 * speck) * shelf;
        let sprouts = (cover * 0.74 + 0.54 * bed).min(1.) * (1. - 0.93 * sand);
        let mature = canopy * (1. - 0.84 * shelf) * (1. - 0.99 * sand);
        grove.cover += edge * (sprouts - grove.cover);
        grove.canopy += edge * (mature - grove.canopy);
        grove.age *= 1. - edge * (0.18 * shelf + 0.53 * sand).min(0.62);
        let turn = bank.out.z.atan2(bank.out.x) - grove.flow;
        grove.flow += edge * (turn.sin().atan2(turn.cos()) + 0.47 * (knots - 0.5));
    }
    if p.y < -1.9 && s.weights[2] > 0.03 {
        let path = super::super::discoveries::forest_path(p);
        // A ship may sit on a mixed-biome shelf. Carry the kelp around
        // the far side of its hull without spreading beyond the bank.
        if s.dominant() != 2 && (path >= 14. || p.y < -35.) {
            return grove;
        }
        let stand = forest::stand(salt, p, path);
        // Sunlit sand, low rough holdfast ridges and tall stands share
        // one footprint with the mantle, school planner and older colonies.
        let closed = 1. - stand.sun;
        grove.cover = (0.09 + 0.52 * cover + 0.54 * stand.roots + 0.47 * stand.crown).min(1.)
            * (0.07 + 0.93 * closed);
        grove.canopy = closed * (0.32 * canopy + 0.83 * stand.crown).min(1.);
        grove.age = (0.67 * age + 0.43 * stand.crown + 0.14 * stand.roots).min(1.);
        grove.flow = grove.flow * 0.56 + stand.flow * 0.44;
        grove.stand = stand;
    }
    grove
}

#[inline]
pub(crate) fn reserved(p: Vec3, r: f32) -> bool {
    world::active().generator >= 5 && super::super::discoveries::reserved(p, r)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn conditions() -> Sample {
        Sample {
            weights: [1., 0., 0., 0., 0., 0., 0.],
            depth: 10.,
            slope: 0.2,
            substrate: 0.5,
            current: 0.45,
            light: 0.65,
            shelter: 0.5,
            volcanic: 0.,
        }
    }
    #[test]
    fn open_lanes_and_mature_groves_cross_signed_boundaries() {
        let mut bare = 0;
        let mut thick = 0;
        let mut total = 0;
        let mut neighbors = 0;
        let mut remote = 0;
        for z in -110..110 {
            for x in -110..110 {
                let p = vec3(x as f32, -10., z as f32);
                let c = grove(2036, p, Y, &conditions()).cover;
                let next = grove(2036, p + Vec3::X, Y, &conditions()).cover;
                let apart = grove(2036, p + Vec3::X * 35., Y, &conditions()).cover;
                if c < 0.1 {
                    bare += 1;
                }
                if c > 0.89 {
                    thick += 1;
                }
                if (next - c).abs() < 0.2 {
                    neighbors += 1;
                }
                if (apart - c).abs() < 0.2 {
                    remote += 1;
                }
                total += 1;
            }
        }
        assert!(bare > total / 6 && thick > total / 10);
        assert!(neighbors > remote + total / 9);
        let p = vec3(-64., -18., 128.);
        let a = grove(81, p - Vec3::X * 0.0001, Y, &conditions());
        let b = grove(81, p + Vec3::X * 0.0001, Y, &conditions());
        assert!((a.cover - b.cover).abs() < 0.002);
        assert_ne!(a.age, grove(34, p, Y, &conditions()).age);
    }
}
