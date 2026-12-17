//! Terrestrial generation. All maps are pure functions of the terrain address.
//! Paths, ecotones, ground pigments, vegetation and visits share these samples.
mod geography;
mod harvest;
pub(super) use harvest::{draw_gatherables,gather};
use super::atoll::Island;
use super::*;
use crate::util::{smoothstep as ramp, vnoise2};
pub(super) use geography::{province, province_anchor, province_at, district, district_idx, Province};
pub(super) use geography::{anchor, inland_view, zone, Biome, Kind, Zone, INLAND};
pub(super) use geography::path_wear;
pub(super) const GRASS_TREAD: f32 = 0.32;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Habitat {
    Grove,
    Rainforest,
    FernGully,
    Meadow,
    Heath,
    Strand,
    Karst,
    Orchard,
}
impl Habitat {
    pub fn name(self) -> &'static str {
        match self {
            Self::Grove => "Palm grove",
            Self::Rainforest => "Rainforest",
            Self::FernGully => "Fern gully",
            Self::Meadow => "Wildflower meadow",
            Self::Heath => "Windward heath",
            Self::Strand => "Strand",
            Self::Karst => "Limestone hills",
            Self::Orchard => "Flowering woodland",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Site {
    pub habitat: Habitat,
    pub forest: f32,
    pub moisture: f32,
    pub light: f32,
    pub flower: f32,
    pub trail: f32,
}
pub(super) fn sign(m: Island) -> f32 {
    if m.id == 0 {
        1.
    } else {
        -1.
    }
}
fn salt(m: Island) -> u32 {
    world::mix(m.seed ^ ((m.id as u64) << 32) ^ 0x91ce21abe) as u32
}
fn climate(m: Island, u: f32, v: f32, scale: f32, id: u32) -> f32 {
    vnoise2((u + 0.48 * v) / scale, (v - 0.48 * u) / scale, salt(m) ^ id)
}
// The curves follow the saddles. They have explicit junctions so a player
// can walk the same route in reverse, even across a regenerated world.
pub(super) fn trail(m: Island, id: usize) -> [Vec3; 8] {
    if world::active().generator >= 8 || id >= 6 {
        geography::trail(m, id)
    } else {
        old_trail(m, id)
    }
}
fn old_trail(m: Island, id: usize) -> [Vec3; 8] {
    let d = sign(m);
    let a = 2.8 * m.phase.sin();
    let b = 2.2 * (m.phase * 2.17).cos();
    let pts = match id {
        0 => [
            (0., 41., 2.45),
            (-8., 43. + b, 3.8),
            (-15., 46., 4.6),
            (-24., 46. + a, 5.6),
            (-34., 45. + b, 6.9),
            (-41. + a, 37., 7.8),
            (-43. + b, 28., 6.45),
            (-37., 28., 5.),
        ],
        1 => [
            (0., -40., 2.49),
            (-9., -42. + a, 3.9),
            (-19. + b, -42., 5.65),
            (-28., -38. + b, 6.25),
            (-30., -28., 5.1),
            (-36. + a, -22., 4.7),
            (-43. + a, -27., 5.7),
            (-44., -38. + a, 6.65),
        ],
        2 => [
            (-21., 28., 5.),
            (-15., 28.5, 4.6),
            (-12., 33., 4.25),
            (-16., 38., 4.6),
            (-15., 46., 4.6),
            (-15., 46., 4.6),
            (-15., 46., 4.6),
            (-15., 46., 4.6),
        ],
        3 => [
            (-44., -38. + a, 6.65),
            (-37., -44. + b, 6.8),
            (-28., -46., 6.2),
            (-19. + b, -42., 5.65),
            (-19. + b, -42., 5.65),
            (-19. + b, -42., 5.65),
            (-19. + b, -42., 5.65),
            (-19. + b, -42., 5.65),
        ],
        _ => {
            let s = if id == 4 { 1. } else { -1. };
            [
                (0., s * 41., 2.44),
                (7., s * 43., 3.1),
                (13., s * (44. + a), 3.8),
                (20., s * 44., 4.3),
                (25., s * 43., 4.4),
                (28., s * 42., 4.4),
                (32., s * 41., 4.4),
                (32., s * 40., 4.4),
            ]
        }
    };
    pts.map(|(x, z, y)| vec3(x, y, z * d))
}
fn road(m: Island, u: f32, v: f32) -> (f32, f32) {
    let mut best = 1000.;
    let mut h = 0.;
    let p = vec2(u, v);
    if v.abs() < 12. || u > 44. || u < -57. || v.abs() > 58. {
        return (32., 0.);
    }
    for k in 0..6 {
        if (k < 4 && (u > 10. || (k % 2 == 0) != (v * sign(m) > 0.)))
            || (k >= 4 && (u < -10. || (k == 4) != (v * sign(m) > 0.)))
        {
            continue;
        }
        let line = old_trail(m, k);
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let x = vec2(a.x, a.z);
            let seg = vec2(b.x, b.z) - x;
            let t = ((p - x).dot(seg) / seg.length_squared().max(0.001)).clamp(0., 1.);
            let r = p.distance_squared(x + seg * t);
            if r < best {
                h = a.y + (b.y - a.y) * t;
                best = r;
            }
        }
    }
    (best.sqrt(), h)
}
fn shore(m: Island, u: f32, v: f32) -> f32 {
    let th = v.atan2(u);
    let a = m.phase;
    let lobes = 3.9 * (th * 3. + a).sin() + 2.65 * (5. * th - a).cos() + 1.5 * (8. * th + a).cos();
    let headland = ramp(0.16, 0.84, climate(m, u, v, 26., 632));
    let radius = (m.rim + 8. + lobes + headland * 6.2).clamp(55., 69.);
    let extension = ramp(3., 16., u.abs()) * ramp(5., 17., (v - m.stream(u)).abs());
    m.rim + (radius - m.rim) * extension
}
pub(super) fn height(m: Island, generator: u32, u: f32, v: f32) -> f32 {
    if generator >= 8 {
        return geography::height(m, generator, u, v);
    }
    let old = m.coast(u, v);
    let r = u.hypot(v);
    let weight =
        ramp(3.5, 14., u.abs()) * ramp(6.8, 15., (v - m.stream(u)).abs()) * ramp(15., 26., r);
    let ridge = climate(m, u, v, 16.7, 4);
    let crags = climate(m, u, v, 7.3, 634);
    let edge = (shore(m, u, v) - r).min(r - m.bowl);
    let uplift = ramp(2., 17., edge);
    let exposure = ramp(3., 15., u) * ramp(43., 23., v.abs());
    let mut y = 0.26 * edge
        + uplift * (2.4 + 9. * ridge + 3. * (crags - 0.5) + 3.2 * exposure)
        + 0.62 * (climate(m, u, v, 3.6, 6321) - 0.5)
        + 0.22 * (climate(m, u, v, 1.6, 566) - 0.5);
    y -= ramp(0., -9., edge) * 4.;
    y = old + (y - old) * weight;
    let (dist, road_y) = road(m, u, v);
    let border = climate(m, u, v, 3.15, 86);
    let trail_mask = ramp(9.4 + border * 1.6, 1.6, dist) * ramp(3.4, 7.7, u.abs());
    y += trail_mask * (road_y + (border - 0.5) * 0.112 - y);
    // A low platform for the forest court. Its two entrances meet the footpaths.
    let court = (u + 29.).hypot(v - 28. * sign(m));
    y += (5. - y) * ramp(13.5, 8.45, court);
    let portal = (u - 32.).abs().max((v.abs() - 42.).abs() + 3.);
    y += (4.4 - y) * ramp(11.9, 6.4, portal);
    y
}
// Both mesh shading and grass placement need the species and the soil
// data. Avoid running the full relief and path survey twice for each root.
pub(super) fn cover(m:Island,u:f32,v:f32)->(Kind,Site) {
    if world::active().generator>=8 {geography::cover(m,u,v)}
    else {(Kind::Grassland,sample(m,u,v))}
}
pub(super) fn sample(m: Island, u: f32, v: f32) -> Site {
    if world::active().generator >= 8 {
        return geography::sample(m, u, v);
    }
    use Habitat::*;
    let r = u.hypot(v);
    let x = v * sign(m);
    let canopy = climate(m, u, v, 20., 111);
    let gaps = climate(m, u, v, 7.2, 8021);
    let leaf = climate(m, u, v, 2.9, 331);
    let ridge = climate(m, u, v, 12., 700);
    let wind = 0.5 + 0.5 * (m.phase + u.atan2(v)).cos();
    let edge = (shore(m, u, v) - r).min(r - m.bowl);
    let beach = ramp(6., 0., edge);
    let opening = ramp(21., 9., (u + 17.).hypot(x - 46.) + 5.5 * (gaps - 0.5));
    let core = ramp(23., 10., (u + 31.).hypot(x + 29.) + 5. * (ridge - 0.5));
    let moisture = (0.12 + 0.52 * canopy + 0.16 * gaps + 0.21 * (1. - wind) + core * 0.45
        - 0.14 * opening)
        .clamp(0., 1.);
    let (dist, _) = road(m, u, v);
    let trail = ramp(1.42 + leaf * 0.48, 0.51 + gaps * 0.16, dist);
    let scrub = 0.62 * canopy + 0.25 * gaps + 0.13 * leaf;
    let forest = (ramp(0.24, 0.75, scrub + 0.11 * (moisture - 0.5)).max(core * 0.96)
        * (1. - 0.94 * opening)
        * (1. - 0.73 * beach))
        .clamp(0., 1.);
    let light = (1. - 0.75 * forest + 0.31 * (gaps - 0.48) + 0.16 * trail).clamp(0.05, 1.);
    let flower = (0.11 + 0.57 * climate(m, u, v, 5., 305) + opening * 0.55 + 0.14 * wind
        - 0.25 * forest)
        .clamp(0., 1.);
    let habitat = if edge < 2.8 {
        Strand
    } else if u > 15. && (v.abs() < 32. || (u - 32.).abs() < 9. && v.abs() < 43.) {
        Karst
    } else if opening > 0.54 || light > 0.74 && flower > 0.68 && wind < 0.74 {
        Meadow
    } else if core > 0.65 || forest > 0.71 && moisture > 0.66 {
        Rainforest
    } else if moisture > 0.67 && ridge < 0.58 {
        FernGully
    } else if forest > 0.37 && flower > 0.48 {
        Orchard
    } else if forest > 0.39 || beach > 0.19 {
        Grove
    } else {
        Heath
    };
    Site {
        habitat,
        forest,
        moisture,
        light,
        flower,
        trail,
    }
}
pub(super) fn reserve(m: Island, u: f32, v: f32) -> bool {
    u.abs() < 3.15
        || (u.abs() < 11.8 && (v.abs() - 31.).abs() < 10.6)
        || (u + 29.).hypot(v - sign(m) * 28.) < 8.55
        || (u - 32.).abs() < 3. && (v.abs() - 41.).abs() < 4.
        || if world::active().generator >= 8 {
            geography::reserved(m, u, v)
        } else {
            road(m, u, v).0 < 1.53
        }
        || karst::reserved(m, u, v)
}

// Keep the original twelve stop indices stable for existing bookmarks and tours.
pub(super) const COUNT: usize = 8;
pub(super) fn title(island: usize, k: usize) -> &'static str {
    [
        "Rainforest",
        "Meadow trail",
        if island == 0 {
            "Moon gate"
        } else {
            "Sun court"
        },
        "Forest cave",
        "Tide hall",
        "Sun shrine",
        "Return gallery",
        "Drowned arch",
    ][k]
}
pub(super) fn standing(m: Island, q: Vec3) -> Vec3 {
    let p = m.point(q.x, q.z, 0.);
    p.with_y(terrain::floor(p.x, p.z) + walking::EYE)
}
pub(super) fn view(mut c: Camera, idx: usize) -> Camera {
    let list = atoll::islands(world::active().seed);
    let m = list[(idx / COUNT) % list.len()];
    let k = idx % COUNT;
    let (p, q) = match k {
        0 | 1 => {
            let route = trail(m, 1 - k);
            let i = if k == 0 { 3 } else { 2 };
            let p = standing(m, route[i]);
            let q = standing(m, route[i + 1]);
            (p, q.with_y(p.y - 0.72))
        }
        2 => (
            standing(m, vec3(-20.8, 0., sign(m) * 28.)),
            m.point(-29., sign(m) * 28., 7.35),
        ),
        3 => (karst::path(m, 0, 0.), karst::path(m, 0, 0.35)),
        4 | 5 => {
            let d = if k == 4 { 1. } else { -1. };
            let p = karst::path(m, k - 4, (41. - 18.2) / 34.);
            (p, m.point(karst::axis(m, 26.4 * d), 26.4 * d, 5.3))
        }
        6 => (
            karst::path(m, 2, 0.392),
            karst::path(m, 2, 0.608).with_y(4.05),
        ),
        _ => (
            m.point(47., m.stream(40.5), -3.45),
            m.point(40.5, m.stream(40.5), -2.8),
        ),
    };
    c.look(p, q);
    c.float = false;
    c.motion = Default::default();
    c.motion.foot = k != 7;
    c.eye = p;
    c.fov = 73.;
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn islands_have_distinct_groves_and_clearings() {
        let mut maps = std::collections::HashSet::new();
        let mut families = [0u32; 8];
        for seed in (0..96).chain([405, 693417, 2036, u64::MAX]) {
            for m in atoll::islands(seed) {
                let mut signature = Vec::new();
                let mut local = [0; 8];
                for i in -15..=15 {
                    for j in -15..=15 {
                        let (u, v) = (i as f32 * 4., j as f32 * 4.);
                        if u.hypot(v) > 67. || height(m, world::active().generator, u, v) < 0.45 {
                            continue;
                        }
                        let site = sample(m, u, v);
                        let label = site.habitat as usize;
                        signature.push((label, (site.forest * 255.) as u8));
                        families[label] += 1;
                        local[label] += 1;
                        for n in [
                            site.forest,
                            site.trail,
                            site.flower,
                            site.moisture,
                            site.light,
                        ] {
                            assert!((0.0..=1.0).contains(&n));
                        }
                    }
                }
                assert!(maps.insert(signature), "identical terrain {seed}/{}", m.id);
                assert!(
                    local[Habitat::Meadow as usize] >= 6
                        && local[Habitat::Rainforest as usize] >= 6,
                    "sparse habitat {local:?} {seed}"
                );
                for id in 0..6 {
                    for p in trail(m, id) {
                        assert!(reserve(m, p.x, p.z));
                        assert!(sample(m, p.x, p.z).trail > 0.95);
                    }
                }
                for i in -10..=10 {
                    let u = i as f32 * 6.;
                    let v = m.stream(u);
                    let y = karst::carve_for(
                        m,
                        u,
                        v,
                        height(m, world::active().generator, u, v),
                        world::active().generator,
                    );
                    assert!(y < -2.5, "seed {seed} channel {u} -> {y}");
                }
            }
        }
        assert!(families.into_iter().all(|n| n > 100));
    }
}
