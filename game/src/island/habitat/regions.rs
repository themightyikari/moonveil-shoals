//! Continuous suitability fields shared by the chart, the water column and
//! seabed growth. Wet shelves are classified from their surroundings; a single
//! ledge, plant root or change of eye height should not change the whole sea.
use super::*;

const N: usize = 129;
const DX: f32 = 16.;
const ORIGIN: f32 = 1024.;
const CLIMATE_FIELD: u64 = 0x7368656c665f3661;

#[derive(Clone, Copy, Default)]
struct Coast {
    depth: f32,
    relief: f32,
    cover: f32,
    flow: f32,
    hard: f32,
    fault: f32,
    base: [f32; 7],
}

pub(super) struct Regions {
    seed: u64,
    cells: Vec<Coast>,
}

impl Regions {
    pub(super) fn new(s: world::Spec) -> Self {
        if s.generator < 5 {
            return Self {
                seed: s.seed,
                cells: Vec::new(),
            };
        }
        Self::from_depth(s, |x, z| {
            -terrain::preview(s.seed, s.generator, s.relief, x, z)
        })
    }

    fn from_depth(s: world::Spec, mut depth: impl FnMut(f32, f32) -> f32) -> Self {
        let key = world::key(s.seed, CLIMATE_FIELD, 0, 0, s.relief as u64);
        let salt = key as u32;
        let (sn, cs) = ((key >> 32) as f32 * (std::f32::consts::TAU / 4294967296.)).sin_cos();
        let point = |k: usize| ((k % N) as f32 * DX - ORIGIN, (k / N) as f32 * DX - ORIGIN);
        let depths: Vec<f32> = (0..N * N)
            .map(|k| {
                let (x, z) = point(k);
                depth(x, z)
            })
            .collect();
        let cells = (0..N * N)
            .map(|k| {
                let (x, z) = point(k);
                let at = |dx: isize, dz: isize| {
                    let bin = |a: isize| a.clamp(0, N as isize - 1) as usize;
                    depths[bin((k / N) as isize + dz) * N + bin((k % N) as isize + dx)]
                };
                let mut mean = 0.;
                let mut low = f32::NEG_INFINITY;
                let mut high = f32::INFINITY;
                let mut bank = 0.;
                let mut lee = 0.;
                // Smooth the shelf on a 64 m footprint. Sample upwind three
                // times farther to find the wake behind emergent ridges.
                for j in -2..=2 {
                    for i in -2..=2 {
                        let d = at(i, j);
                        let coeff = ((3 - i.abs()) * (3 - j.abs())) as f32;
                        mean += d.max(0.) * coeff;
                        high = high.min(d);
                        low = low.max(d);
                        bank += ramp(20., 0., d) * coeff;
                    }
                }
                let d = mean / 81.;
                for c in [-0.46, 0., 0.46] {
                    let mut wind = 0.0f32;
                    for dist in [1., 2., 3., 5., 7.] {
                        let h = at(
                            ((cs - sn * c) * dist).round() as isize,
                            ((sn + cs * c) * dist).round() as isize,
                        );
                        wind = wind.max(ramp(14., -1., h) * (1. - dist * 0.061));
                    }
                    lee += wind / 3.;
                }
                let cover = 0.58 * lee + 0.42 * bank / 81.;
                let relief = ramp(2., 46., low - high);
                let u = x * cs + z * sn;
                let v = z * cs - x * sn;
                let noise = |x, z, m| vnoise2(x, z, salt ^ m) - 0.5;
                // Warp the regional contours on a second length scale. These
                // are continuous in world space and have no 64 m tile origin.
                let a =
                    u + 56. * noise(u / 132., v / 83., 0x13) + 18. * noise(u / 64., v / 41., 0x34);
                let b =
                    v + 44. * noise(u / 91., v / 113., 0x71) + 14. * noise(u / 47., v / 76., 0x81);
                let belt = 1. - ramp(0.008, 0.241, noise(a / 96., b / 262., 0xf1).abs());
                let fault = belt * (0.50 + 0.50 * relief);
                let flow = ((0.69 + 0.38 * noise(a / 181., b / 101., 0xc3)) * (1. - 0.68 * cover)
                    + relief * 0.16)
                    .clamp(0., 1.);
                let hard =
                    (0.27 + 0.41 * relief + 0.15 * fault + 0.63 * noise(a / 92., b / 134., 0x38))
                        .clamp(0., 1.);
                let base = std::array::from_fn(|i| {
                    let s = (i as u32 + 1) * 0x1938b;
                    0.72 * noise((a + 0.19 * b) / 189., b / 158., s)
                        + 0.26 * noise(a / 73., (b - 0.26 * a) / 97., s ^ 0x81)
                });
                Coast {
                    depth: d,
                    relief,
                    cover,
                    flow,
                    hard,
                    fault,
                    base,
                }
            })
            .collect();
        Self {
            seed: s.seed,
            cells,
        }
    }

    fn at(&self, p: Vec3) -> Coast {
        let axis = |x: f32| {
            let tx = ((x + ORIGIN) / DX).clamp(0., (N - 1) as f32);
            let i = (tx as usize).min(N - 2);
            (i, tx - i as f32)
        };
        let (i, u) = axis(p.x);
        let (j, v) = axis(p.z);
        let k = i + j * N;
        let a = &self.cells;
        let bilerp = |get: &dyn Fn(&Coast) -> f32| {
            lerp(
                lerp(get(&a[k]), get(&a[k + 1]), u),
                lerp(get(&a[k + N]), get(&a[k + N + 1]), u),
                v,
            )
        };
        Coast {
            depth: bilerp(&|p| p.depth),
            relief: bilerp(&|p| p.relief),
            flow: bilerp(&|p| p.flow),
            cover: bilerp(&|p| p.cover),
            hard: bilerp(&|p| p.hard),
            fault: bilerp(&|p| p.fault),
            base: std::array::from_fn(|i| bilerp(&|p| p.base[i])),
        }
    }

    pub(super) fn integrate(&self, p: Vec3, b: Bed, accent: [f32; 7], mut scene: Sample) -> Sample {
        let c = self.at(p);
        let depth = scene.depth;
        // Use a shared ecological depth throughout each shelf, including
        // shallow swimming lanes. Only detached open water takes on its own
        // pelagic palette. A deep trench never paints the surface black.
        let relative = p.y - b.floor;
        let offshore = ramp(12., 37., relative) * ramp(18., 48., -b.floor);
        let d = lerp(lerp(c.depth, (-b.floor).max(0.), 0.34), depth, offshore);
        let shelter = 0.78 * c.cover + 0.22 * b.shelter;
        let hard = c.hard * 0.75 + b.substrate * 0.25;
        let crack = c.fault * 0.8 + b.fracture * 0.2;
        let plain = 1. - c.relief;
        let fertile = ramp(0., 9., d) * ramp(36., 18., d);
        let channel = ramp(9., 31., d);
        let deep = ramp(36., 70., d);
        let surface = 1. - ramp(13., 32., depth);
        let exposed = 1. - shelter;
        let mut score = [
            0.57 + 0.24 * shelter + 0.12 * c.relief + 0.08 * b.swirl
                - 0.47 * deep
                - 0.46 * offshore,
            0.60 + 0.25 * shelter + 0.15 * (1. - hard) - 0.77 * ramp(9., 21., d) - 0.55 * offshore,
            0.35 + 0.23 * hard + 0.17 * c.flow + 0.22 * fertile
                - 0.64 * ramp(18., 36., d)
                - 0.48 * offshore,
            0.39 + 0.45 * crack + 0.22 * channel + 0.09 * hard
                - 0.56 * ramp(12., 3., d)
                - 0.23 * deep
                - 0.43 * offshore,
            0.26 + 0.23 * exposed + 0.25 * channel + 0.14 * c.relief + 0.57 * offshore
                - 0.55 * deep,
            0.02 + 1.04 * deep + 0.08 * c.relief - 0.77 * surface,
            0.46 + 0.22 * plain + 0.24 * b.patch + 0.07 * ramp(1., 9., d)
                - 0.71 * ramp(17., 32., d)
                - 0.50 * offshore,
        ];
        // Retain the previous ecosystem's preference on particularly
        // well-suited patches (exposed ridges, sheltered coves, reefs).
        for i in 0..7 {
            score[i] += c.base[i] + 0.13 * scene.weights[i];
        }
        // Normalise relative to the strongest competitor. Typical ecotones
        // are several metres wide even across the steep regional gradients.
        let max = score.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let weights = score.map(|v| ((v - max) * 24.).exp2());
        let total = weights.iter().sum::<f32>();
        scene.weights = weights.map(|v| v / total);
        let opal = super::super::nacre::sample(self.seed, p);
        if opal.region > 0. {
            let mix = 0.989 * opal.region * ramp(1., 5., depth);
            for w in &mut scene.weights {
                *w *= 1. - mix;
            }
            scene.weights[MOON] += mix;
            scene.current = lerp(scene.current, 0.19 + 0.33 * opal.cavern, mix);
            scene.volcanic = lerp(scene.volcanic, 0.01, mix);
            scene.shelter = lerp(scene.shelter, 0.51 + 0.43 * opal.cavern, mix);
            scene.substrate = lerp(scene.substrate, 0.43 + opal.cavern * 0.31 + opal.shelf * 0.47, mix);
        }
        let basin = super::super::midnight::sample(self.seed, p);
        if basin.region > 0. {
            let mix = 0.988 * basin.region * ramp(18., 42., depth);
            for w in &mut scene.weights {
                *w *= 1. - mix;
            }
            scene.weights[ABYSS] += mix;
            scene.current = lerp(scene.current, 0.23 + 0.27 * basin.cavern, mix);
            scene.volcanic = lerp(scene.volcanic, 0.03, mix);
            scene.shelter = lerp(scene.shelter, 0.91, basin.cavern * mix);
            scene.substrate = lerp(scene.substrate, 0.35 + basin.cavern * 0.56 - 0.24 * basin.plain, mix);
        }
        // Warm, mineral-laden water follows the fracture. The old flow field
        // has the same water colour but fewer hot colonies and fewer plumes.
        let fault = super::super::ember::sample(self.seed, p);
        if fault.region > 0. {
            let mix = 0.983 * fault.region * ramp(-2., -8., b.floor) * ramp(80., 56., depth);
            for w in &mut scene.weights {
                *w *= 1. - mix;
            }
            scene.weights[EMBER] += mix;
            scene.current = lerp(scene.current, 0.49 + 0.32 * fault.vents, 0.71 * mix);
            scene.volcanic = lerp(
                scene.volcanic,
                0.85 - 0.69 * fault.dormant + 0.15 * fault.lava,
                mix,
            );
            scene.substrate = lerp(scene.substrate, 0.83 + 0.17 * fault.dormant, mix);
        }
        // Preserve the color and current across the submerged town, even
        // in the saddle separating the isolated monument from the court.
        let city = super::super::ruins::sample(self.seed, p);
        if city.region > 0. {
            let mix = 0.976 * city.region * ramp(-2., -7., b.floor) * ramp(72., 41., depth);
            for w in &mut scene.weights {
                *w *= 1. - mix;
            }
            scene.weights[RUINS] += mix;
            scene.current = lerp(scene.current, 0.38, 0.62 * mix);
            scene.shelter = lerp(scene.shelter, 0.82, city.court);
            let roadbed = city.court.max(city.street).max(city.monument);
            scene.substrate = lerp(scene.substrate, 0.12 + 0.22 * (1. - city.dune), roadbed);
        }
        // Keep a common water mass over the shoals, coral pillars and
        // aircraft. It falls away down the scarp to the deeper ecosystem.
        let bank = super::super::pacific::sample(self.seed, p);
        if bank.reef > 0. {
            let mix = 0.97 * bank.reef * ramp(-2., -7., b.floor) * ramp(93., 46., depth);
            for w in &mut scene.weights {
                *w *= 1. - mix;
            }
            scene.weights[PACIFIC] += mix;
            scene.current = lerp(scene.current, 0.85, 0.6 * bank.drop);
            scene.substrate = lerp(scene.substrate, 0.97, bank.tower);
            scene.substrate = lerp(scene.substrate, 0.08, bank.sand);
        }
        // A leeward bank has a common water mass above its coral shelf,
        // twin tidal cuts and dry berm. Keep the accent overrides for
        // named landings and caves, and let the deep end fade naturally.
        let refuge = super::super::lagoon::inlet(self.seed, p)
            * ramp(-18., -6., b.floor)
            * ramp(8., 1.5, b.floor);
        if refuge > 0. {
            let mix = 0.94 * ramp(0.02, 0.86, refuge);
            for w in &mut scene.weights {
                *w *= 1. - mix;
            }
            scene.weights[LAGOON] += mix;
        }
        // Crossfade chart and cave anchors after normalisation. A large
        // exponent here would make short, abrupt transitions at the edge.
        let peak = accent.into_iter().fold(0., f32::max);
        if peak > 0. {
            let mix = ramp(0., 0.91, peak);
            let focus = accent.map(|v| v * v * v);
            let sum = focus.iter().sum::<f32>().max(f32::MIN_POSITIVE);
            for (a, b) in scene.weights.iter_mut().zip(focus) {
                *a = lerp(*a, b / sum, mix);
            }
        }
        scene.shelter = lerp(scene.shelter, c.cover, 0.28);
        scene.current = lerp(scene.current, c.flow, 0.31);
        scene.substrate = lerp(scene.substrate, c.hard, 0.28);
        scene.volcanic = scene
            .volcanic
            .max(scene.weights[EMBER] * (0.52 + 0.48 * crack));
        scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Synthetic archipelago with a shallow shelf, the outer break and a
    // trench. No dependence on the global world singleton or on test order.
    fn sound(x: f32, z: f32) -> f32 {
        let reach = z + 48. * (x * 0.017).sin();
        8. + 3. * (x * 0.009).cos() + 6. * ramp(-410., -60., reach) + 62. * ramp(65., 730., reach)
    }
    fn chart(seed: u64) -> Regions {
        Regions::from_depth(
            world::Spec {
                seed,
                ..world::DEFAULT
            },
            sound,
        )
    }
    fn evaluate(c: &Regions, x: f32, z: f32, offset: f32) -> Sample {
        let d = sound(x, z);
        let y = (offset - d).min(-1.);
        c.integrate(
            vec3(x, y, z),
            Bed {
                floor: -d,
                top: -d,
                patch: 0.42,
                swirl: 0.48,
                substrate: 0.34,
                ..Bed::default()
            },
            [0.; 7],
            Sample {
                weights: [0.; 7],
                depth: -y,
                slope: 0.1,
                substrate: 0.4,
                current: 0.55,
                light: 0.79,
                shelter: 0.21,
                volcanic: 0.1,
            },
        )
    }

    #[test]
    fn regional_cores_remain_coherent_outside_the_seven_landings() {
        let a = chart(2036);
        let b = chart(2036);
        let c = chart(81);
        let (mut strong, mut margin, mut next, mut changed, mut column, mut total) =
            (0, 0, 0, 0, 0, 0);
        let mut count = [0u32; 7];
        for j in -59..=59 {
            for i in -59..=59 {
                let (x, z) = (i as f32 * 16., j as f32 * 16.);
                let s = evaluate(&a, x, z, 5.7);
                assert_eq!(s.weights, evaluate(&b, x, z, 5.7).weights);
                let h = s.dominant();
                count[h] += 1;
                strong += usize::from(s.weights[h] > 0.70);
                margin += usize::from(s.weights[h] < 0.60);
                next += usize::from(h == evaluate(&a, x + 5., z, 5.7).dominant());
                column += usize::from(h == evaluate(&a, x, z, 1.).dominant());
                changed += usize::from(h != evaluate(&c, x, z, 5.7).dominant());
                total += 1;
            }
        }
        eprintln!("Regional profile {count:?}, {strong} cores, {margin} blends, {next} neighbors, {column} column matches, {changed} changed seed, {total} total");
        assert!(count.iter().all(|v| *v > 30));
        assert!(strong * 100 > total * 55 && margin * 100 > total * 3);
        assert!(next * 100 > total * 88 && column * 100 > total * 94);
        assert!(changed * 100 > total * 30);
    }

    #[test]
    fn signed_region_seams_and_surface_over_trench() {
        let a = chart(405);
        for k in -15..=15 {
            for j in -15..=15 {
                let (x, z) = (64. * k as f32, 64. * j as f32);
                let lo = evaluate(&a, x - 0.001, z - 0.001, 3.);
                let hi = evaluate(&a, x + 0.001, z + 0.001, 3.);
                assert!(lo
                    .weights
                    .into_iter()
                    .zip(hi.weights)
                    .all(|(u, v)| (u - v).abs() < 0.01));
                assert!((lo.weights.iter().sum::<f32>() - 1.).abs() < 0.00001);
                if sound(x, z) > 70. {
                    assert_ne!(evaluate(&a, x, z, 130.).dominant(), ABYSS);
                }
            }
        }
    }
}
