//! Growth and migration outside the resident showcases. The same field of
//! addresses is read from either side of a tile boundary. Geometry detail
//! affects tessellation, never a neighbour's footprint or a fish's course.
use super::super::{clearance, habitat, shoal};
use super::*;
use crate::util::{smoothstep as ramp, vnoise2};

const GROWTH: u64 = 0x696e_7465_7274_6964;
const TIDE: u64 = 0x6d69_6772_616e_7473;
mod gardens;
mod tableaux;

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Palm,
    Heath,
    Meadow,
    Kelp,
    Table,
    Bough,
    Flute,
    Smoker,
    Crown,
    Garden,
}
#[derive(Clone, Copy)]
struct Patch {
    colony: Option<ecology::Grove>,
    p: Vec3,
    slope: Vec3,
    seed: u64,
    bed: usize,
    form: Form,
    h: f32,
    r: f32,
    spread: f32,
}
impl Patch {
    // The coastal pass also plants dry ground beyond an atoll's original
    // radius. A district can extend onto that ground after grading. Reserve
    // the leaning crown and the satellite palms of a family at both LODs.
    fn dry_land_reserved(&self, districts: &[terrain::District]) -> bool {
        if self.p.y <= 0. {
            return false;
        }
        let reach = if self.form == Form::Palm {
            (self.h * 0.75).max(2.27 + self.h * 0.52)
        } else {
            self.spread * 1.5
        };
        over_terrace(districts, self.p, reach)
            || self.p.with_y(0.).distance(terrain::lagoon::CENTRE) < 18. + reach
    }

    fn center(&self) -> Vec3 {
        self.p + Y * (self.h * 0.5)
    }
    fn envelope(&self) -> f32 {
        // Include the underside of the rock (not just the living crown).
        // Include the extra reach of the moving crown on a tall plant.
        let down = match self.form {
            Form::Palm | Form::Meadow | Form::Heath => 0.50,
            Form::Kelp => 0.58,
            _ => 0.76,
        };
        (self.h * down).hypot(self.spread) + 0.26f32.max(self.crown_motion())
    }

    fn crown_motion(&self) -> f32 {
        if self.form == Form::Kelp && self.colony.is_some() {
            // Match clearance::sway, with flutter at the end of a blade.
            (0.23 * self.h + 0.26).min(0.72)
        } else {
            0.
        }
    }

    fn crown_gap(&self) -> f32 {
        if self.form == Form::Garden {
            return 0.46 + (self.h * 0.102).min(0.20);
        }
        let reach = self.crown_motion();
        if reach > 0. {
            // Motion shell, vertical half-cell and blade tip allowance.
            reach + 0.29 + 0.10 + 0.06
        } else {
            0.32
        }
    }

    fn near_orbit(&self, p: Vec3, r: f32, b: f32) -> bool {
        let d = p - self.p;
        let horizontal = ((d.x.hypot(d.z) - r).abs()
            - self.spread
            - 0.23
            - (self.crown_motion() - self.r * 0.32).max(0.))
        .max(0.);
        let vertical = (d.y - self.h - self.crown_gap())
            .max(-d.y - self.h * 0.27 - 0.23)
            .max(0.);
        horizontal.hypot(vertical) < b
    }
}

// Reserve the near-surface schools before the forest grows. Each
// swim lane depends only on geology, resident geometry, and its cell seed.
struct Nursery {
    center: Vec3,
    r: f32,
    guard: f32,
    count: usize,
    size: f32,
    speed: f32,
    id: usize,
    phase: f32,
}
fn reef_schools(seed: u64, i: i32, j: i32) -> Vec<Nursery> {
    let mut schools = Vec::new();
    // A sunlit shelf school and a lower, widely spaced visiting group can
    // share a deep water column. Vertical bands never cross. Large fish can
    // roam farther on the lower route without crossing the reef grazers.
    for (layer, side) in [(1, 6), (2, 5)] {
        let step = 64. / side as f32;
        for z in j * side - 1..(j + 1) * side + 1 {
            for x in i * side - 1..(i + 1) * side + 1 {
                let mut g = Rng::new(world::key(seed, TIDE, x, z, layer));
                let upper = layer == 1;
                let jitter = if upper { 1.46 } else { 0.91 };
                let u = step * (x as f32 + 0.5) + jitter * g.sym();
                let v = step * (z as f32 + 0.5) + jitter * g.sym();
                if u.abs().max(v.abs()) > 1023. {
                    continue;
                }
                let wet = -terrain::rock_top(u, v);
                if wet < if upper { 4.1 } else { 13. } {
                    continue;
                }
                let survey = habitat::column(u, v);
                let bed = survey.dominant();
                let canopy_school = bed == 2 && upper && world::active().generator >= 5;
                // Fish travel round the outside of a canopy. Densely occupied
                // nursery rings were shearing entire beds into short stumps.
                if world::active().generator >= 5 && matches!(bed, 0 | 2 | 3) {
                    let cover = ecology::grove(seed, vec3(u, -wet, v), Y, &survey).canopy;
                    let closed = if canopy_school {
                        0.30 + 0.44 * cover
                    } else if bed == 2 {
                        0.48 + 0.44 * cover
                    } else {
                        0.43 * cover
                    };
                    if g.chance(closed) {
                        continue;
                    }
                }
                let id = if canopy_school {
                    [0, 1, 7, 2, 5, 6, 7][g.below(7)]
                } else if !upper {
                    [2, 3, 5, 5, 6, 7, 8, 8, 9, 9, 4][g.below(11)]
                } else {
                    match bed {
                        2 | 4 => [2, 5, 7, 3, 6, 0, 4, 2, 5][g.below(9)],
                        3 => [1, 3, 6, 2, 7][g.below(5)],
                        5 => [5, 7, 2, 4][g.below(4)],
                        _ => [0, 1, 4, 6, 7][g.below(5)],
                    }
                };
                let size = [0.61, 0.46, 0.75, 0.96, 0.69, 0.94, 0.63, 0.43, 1.84, 1.21][id]
                    * if canopy_school {
                        g.range(0.61, 0.96)
                    } else if world::active().generator >= 5 {
                        g.range(0.72, 1.19)
                    } else {
                        g.range(0.89, 1.19)
                    };
                let count = match id {
                    8 | 9 => 1,
                    3 => 2,
                    7 => 5 + g.below(4),
                    _ => 3 + g.below(4),
                };
                let guard = if id == 9 {
                    1.63 * size + 0.37
                } else if count == 1 {
                    1.14 * size + 0.34
                } else {
                    // 0.46m of vertical stagger, 0.24m across the current
                    // and 0.18m of heave fit within this extra clearance.
                    1.14 * size + 0.73
                };
                // Confine the complete sweep to this cell at every phase.
                let max_radius = step * 0.5 - jitter - guard - 0.02;
                let radius = if canopy_school {
                    // Smaller grazers circle the gaps among the upper blades.
                    // Their shorter route leaves more of the kelp intact.
                    g.range(1.37, 2.36)
                } else {
                    g.range(1.98, 3.43)
                }
                .max(1.94 * size * count as f32 / 5.5)
                .min(max_radius);
                let start = if upper { 1.15 + guard } else { 6.92 + guard };
                let end: f32 = if upper { 6.89 - guard } else { 12.65 - guard };
                let target = g.range(start, end.max(start)).min(wet * 0.55).max(start);
                for (t, r) in [
                    (target, radius),
                    ((target * 0.78).max(start), radius * 0.85),
                    (start, radius * 0.72),
                ] {
                    let center = vec3(u, -t, v);
                    if !safe_ring(center, r, guard, &[]) {
                        continue;
                    }
                    let count = count.min((r * 5.67 / (1.94 * size)) as usize).max(1);
                    schools.push(Nursery {
                        center,
                        r,
                        guard,
                        size,
                        count,
                        id,
                        speed: g.range(0.42, 0.79)
                            * (0.69 + size * 0.52)
                            * if g.chance(0.5) { 1. } else { -1. }
                            / r,
                        phase: g.f32() * TAU,
                    });
                    break;
                }
            }
        }
    }
    schools
}
// The mantle only sees the animal meshes owned by its own tile. A broad
// fan on a ridge can extend beyond that tile into the next nursery, whose
// paths can be reconstructed here from the same independent cell seeds.
pub(crate) fn border_routes(i: i32, j: i32) -> impl Fn(Vec3, f32) -> bool {
    let routes = reef_schools(world::active().seed, i, j);
    let center = vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.);
    let neighbors: Vec<_> = routes
        .into_iter()
        .filter(|s| {
            let offset = s.center - center;
            offset.x.abs().max(offset.z.abs()) >= 32.
        })
        .collect();
    move |point, radius| {
        let delta = point - center;
        if delta.x.abs().max(delta.z.abs()) + radius < 32. {
            return false;
        }
        neighbors.iter().any(|s| {
            let d = point - s.center;
            let separation = (d.x.hypot(d.z) - s.r).hypot(d.y);
            separation < radius + s.guard + 0.12
        })
    }
}

fn settlement(seed: u64, x: i32, z: i32, slot: u64, zoned: bool, g: &mut Rng) -> (f32, f32) {
    let u = g.range(0.08, 0.92);
    let v = g.range(0.08, 0.92);
    if !zoned {
        return (4. * (x as f32 + u), 4. * (z as f32 + v));
    }
    let mut mother = Rng::new(world::key(seed, GROWTH, x, z, 0));
    let px = 4. * x as f32 + mother.range(-1.93, 5.93);
    let pz = 4. * z as f32 + mother.range(-1.93, 5.93);
    if slot == 0 {
        return (px, pz);
    }
    let a = TAU * (u - 0.08) / 0.84;
    let d = 0.66 + 2.53 * v * v;
    let twist = 0.89 + 0.92 * vnoise2(px * 0.041, pz * 0.061, seed as u32 ^ 0x31b2);
    let (s, c) = twist.sin_cos();
    (
        px + d * (a.cos() * c - 0.63 * a.sin() * s),
        pz + d * (a.cos() * s + 0.63 * a.sin() * c),
    )
}

#[cfg(test)]
#[test]
fn recruitment_can_cross_cell_and_tile_edges() {
    for seed in [405u64, 693417, 2036] {
        let mut crosses = 0;
        for z in -100..100 {
            let point = |slot| {
                settlement(
                    seed,
                    15,
                    z,
                    slot,
                    true,
                    &mut Rng::new(world::key(seed, GROWTH, 15, z, slot)),
                )
            };
            let (x, _) = point(0);
            for k in [1, 2] {
                let p = point(k);
                assert_eq!(p, point(k));
                if (p.0 >= 64.) != (x >= 64.) {
                    crosses += 1;
                }
            }
        }
        assert!(crosses >= 12);
    }
}

fn plan(seed: u64, x: i32, z: i32, slot: u64, zoned: bool, nursery: &[Nursery]) -> Option<Patch> {
    use Form::*;
    let key = world::key(seed, GROWTH, x, z, slot);
    let mut g = Rng::new(key);
    // The integer site is just a stable random key. Mothers can drift into
    // adjacent cells, and juveniles disperse freely across tile boundaries.
    let (x, z) = settlement(seed, x, z, slot, zoned, &mut g);
    if x.abs().max(z.abs()) > 1023. {
        return None;
    }
    let patch = vnoise2(
        (x + 0.54 * z) / 13.,
        (z - 0.55 * x) / 7.,
        seed as u32 ^ 0xc391,
    );
    // Low, broken shoals around the base of larger outcrops leave winding
    // ribbons of exposed sand running between mature colonies.
    if !zoned && !g.chance(0.33 + 0.63 * ramp(0.17, 0.72, patch)) {
        return None;
    }
    let (p, normal) = terrain::bed_contact(x, z);
    // A ruin can project beyond the island footprint. Reject here,
    // before building its plants and clearance volumes at either LOD.
    if p.y > 0. && crate::island::temples::reserved(p) {
        return None;
    }
    if zoned && world::active().generator >= 6 && atoll::reserved(seed, p) {
        return None;
    }
    if zoned && super::super::hollows::gap(p) < 1.4 {
        return None;
    }
    if zoned && p.y > 0.55 && island_strand(seed, p) {
        // These palms and their understory already live on the resident island.
        return None;
    }
    // Sheer faces instead support the encrusting layer oriented along
    // triangle normals. Avoid vertical trees growing out of these walls.
    if normal.y < 0.48 {
        return None;
    }
    let sample = habitat::column(x, z);
    let colony = zoned.then(|| ecology::grove(seed, p, normal, &sample));
    let dominant = sample.dominant();
    let bank = colony.map_or(0., |f| f.stand.bank);
    let forest = (dominant == 2 || bank > 0.18) && p.y < -1.9 && zoned;
    let lagoon = !forest && dominant == 1 && zoned && p.y > -22.;
    if let Some(f) = colony {
        // A second wave of recruitment can survive only in the sheltered
        // interior. Both attempts sample the same continuous nursery field.
        let chance = if p.y > 0.55 {
            if slot > 0 {
                return None;
            }
            if lagoon {
                let sand = crate::island::lagoon::sample(seed, p);
                (0.45 + 0.62 * patch) * (1. - 0.68 * ramp(1.35, 0.56, p.y) * sand.beach)
            } else {
                0.29 + 0.67 * patch
            }
        } else if forest {
            if slot == 0 {
                0.09 + 0.84 * f.cover + 0.45 * f.canopy
            } else {
                0.28 * f.stand.roots * f.cover + 0.93 * f.canopy.powf(1.41)
            }
        } else if lagoon {
            if slot == 0 {
                0.022 + 0.82 * f.canopy + 0.29 * f.cover
            } else {
                0.28 * f.cover * f.canopy
            }
        } else if slot == 0 {
            0.145 + 0.84 * f.canopy + 0.18 * f.cover
        } else {
            0.43 * f.canopy.powi(2)
        };
        let patch = ecology::settlement(seed, p);
        let chance = if p.y > -0.65 {
            chance
        } else {
            let shelter = if forest { 0.65 } else { 0.26 };
            let flourish = if slot == 0 { 1.30 } else { 1.86 };
            let light = shelter + (flourish - shelter) * patch;
            chance * light * if slot == 2 { patch * 0.75 } else { 1. }
        };
        if !g.chance(chance) {
            return None;
        }
    }
    let mut bed = dominant;
    if g.chance(if zoned { 0.18 } else { 0.29 }) {
        let mut pick = g.f32();
        for (k, w) in sample.weights.iter().enumerate() {
            pick -= w;
            if pick <= 0. {
                bed = k;
                break;
            }
        }
    }
    let wet = -p.y;
    let (form, h, r) = if p.y > 0.55 {
        let grove = if lagoon {
            0.54 + 0.37 * patch
        } else {
            0.33 + 0.42 * patch
        };
        // Wind exposure cuts the tall canopy back to low pandanus on the
        // bluff. Keep the same skyline in both streamed detail levels.
        let sheltered = !lagoon || p.y < 4.2 + 5.4 * patch;
        if g.chance(grove) && sheltered && sample.slope < 0.82 && normal.y > 0.74 {
            let h = g.range(4.8, 11.) * (0.72 + patch * 0.54);
            (Palm, h, h * 0.51)
        } else {
            let h = g.range(0.9, 2.6);
            (Heath, h, h * 0.92)
        }
    } else if wet < 0.8 {
        return None;
    } else if lagoon {
        let f = colony.expect("zoned lagoon has an ecology sample");
        bed = 1;
        if wet < 1.51 || normal.y < 0.70 || g.chance(0.49 * (1. - f.cover)) {
            let h = (g.range(0.16, 0.74) * (0.59 + f.age)).min(wet - 0.71);
            (Meadow, h, h * 1.25)
        } else {
            let strength = f.age * 0.63 + f.canopy * 0.37;
            let size = if slot > 0 {
                g.range(0.47, 1.06)
            } else if g.chance(0.11 + 0.76 * strength.powi(2)) {
                g.range(2.47, 4.88)
            } else {
                0.67 + 1.98 * g.f32().powf(1.19)
            };
            let h = (size * (0.53 + 0.76 * strength)).min(wet - 0.94);
            let r = (h * g.range(0.65, 1.26)).min(2.74);
            (Garden, h, r)
        }
    } else if forest && colony.is_some_and(|f| f.stand.sun > 0.63) {
        // A few short shoots in the light, with no mature stipes or stone.
        let h = g.range(0.15, 0.42);
        (Meadow, h, h * 1.24)
    } else if forest && normal.y > 0.59 && wet < 41. && g.chance(0.96) {
        // Young stipes compete for light on the underside, mature ones
        // flatten into rafts just below low water. Most have no hard core.
        let grove = colony.expect("zoned forest has sampled ecology");
        let stand = grove.stand;
        let height = (wet - 0.98).min(21.3);
        let age = grove.age;
        let h = if g.chance(0.06 + 0.77 * stand.crown + 0.23 * age + 0.37 * bank) {
            height * g.range(0.88, 1.)
        } else if stand.roots > 0.37 {
            height.min(g.range(1.24, 4.92) * (0.59 + 0.71 * age))
        } else {
            height * g.range(0.21, 0.77) * (0.68 + 0.5 * age)
        };
        let wide = (0.71 + h * 0.144 + 0.88 * stand.roots).min(2.18);
        let width = wide * g.range(0.78, 1.12) * (1. - 0.42 * bank);
        // Preserve a swimming gap between the opposing banks even when
        // the upper blades are fully extended on the current.
        let path = super::super::discoveries::forest_path(p);
        let r = width.min((path - 2.55) / 1.54);
        if r < 0.43 {
            return None;
        }
        (Kelp, h, r)
    } else if wet < 1.9
        || normal.y < 0.66
        || g.chance(colony.map_or(0.28 * (1.2 - patch), |f| 0.09 + 0.36 * (1. - f.canopy)))
    {
        let h = g.range(0.39, 1.04).min(wet - 0.3);
        (Meadow, h, h * 1.3)
    } else {
        let tall = normal.y > 0.75
            && slot == 0
            && g.chance(colony.map_or(0.29 + 0.37 * patch, |f| {
                0.16 + 0.32 * f.age + 0.27 * f.canopy
            }));
        let k = if let Some(f) = colony.filter(|_| g.chance(0.77)) {
            (f.family + 0.085 * g.sym()).rem_euclid(1.)
        } else {
            g.f32()
        };
        let kind = if zoned {
            match bed {
                0 if k < 0.36 => Bough,
                0 if k < 0.73 => Crown,
                0 => Table,
                1 if k < 0.38 => Bough,
                1 if k < 0.66 => Table,
                1 if k < 0.79 => Flute,
                1 => Crown,
                2 if wet < 36. => Kelp,
                3 if k < 0.58 => Smoker,
                3 if k < 0.79 => Flute,
                3 => Bough,
                4 if k < 0.61 => Table,
                4 if k < 0.82 => Flute,
                4 => Bough,
                5 if k < 0.43 => Flute,
                5 if k < 0.77 => Bough,
                5 => Crown,
                _ if k < 0.3 => Kelp,
                _ if k < 0.69 => Bough,
                _ => Flute,
            }
        } else {
            match bed {
                2 if k < 0.56 => Kelp,
                3 if k < 0.39 => Smoker,
                5 if k < 0.44 => Flute,
                0 if k < 0.24 => Crown,
                1 | 6 if k < 0.2 => Table,
                4 if k < 0.19 => Kelp,
                _ => [Table, Bough, Bough, Flute, Crown][g.below(5)],
            }
        };
        let size = if let Some(f) = colony {
            let mature = if tall {
                2.74 + 5.48 * g.f32().powf(1.31)
            } else if slot > 0 {
                0.38 + 1.49 * g.f32().powi(2)
            } else {
                0.61 + 2.84 * g.f32().powf(1.60)
            };
            (mature * (0.57 + 0.81 * f.age)).clamp(0.36, if kind == Kelp { 5.63 } else { 7.97 })
        } else if tall {
            g.range(2.1, 4.3)
        } else {
            g.range(0.74, 2.)
        };
        let h = (size
            * match kind {
                Kelp => 2.5,
                Smoker => 1.44,
                Table => 0.71,
                _ => 1.,
            })
        .min(wet - 0.8);
        let r = match kind {
            Kelp => (h * 0.32).clamp(0.8, 1.9),
            Table => h.min(2.3),
            Smoker => h * 0.39,
            _ => h * 0.57,
        };
        let r = if zoned {
            (r * g.range(0.74, 1.17)).min(2.52)
        } else {
            r
        };
        (kind, h, r)
    };
    if zoned && p.y < -1. && sample.weights[3] > 0.08 && crate::island::ember::gap(seed, p) < 1.15 {
        return None;
    }
    if zoned
        && p.y < -1.
        && (crate::island::midnight::gap(seed, p) < 1.15
            || crate::island::nacre::gap(seed, p) < 1.15)
    {
        return None;
    }
    if zoned && p.y < -1. && sample.weights[6] > 0.08 {
        let town = crate::island::ruins::sample(seed, p);
        if town.street > 0.25 || town.court > 0.28 || town.monument > 0.25 {
            return None;
        }
    }
    if zoned && p.y < -1. && !forest && !lagoon && sample.weights[4] > 0.08 {
        // Keep colonies on the eroded rims. The crown and the sand are
        // claimed by the tower gardens and the wreck scatter respectively.
        let shelf = crate::island::pacific::sample(seed, p);
        if shelf.sand > 0.55
            || shelf.tower > 0.40
            || h > 2.4 && (shelf.drop > 0.34 || shelf.tower.max(shelf.sand) > 0.19)
        {
            return None;
        }
    }
    let mut a = Patch {
        colony,
        p,
        slope: vec3(-normal.x, 0., -normal.z) / normal.y,
        seed: key,
        bed,
        form,
        h,
        r,
        spread: if form == Garden {
            1.07 * r + 0.24
        } else if form == Kelp && zoned {
            r * 1.54
        } else if matches!(form, Palm | Meadow | Heath) {
            r
        } else {
            (1.62 * r).max(g.range(1.42, 2.72)).min(3.28)
        },
    };
    for s in nursery {
        if a.near_orbit(s.center, s.r, s.guard) {
            let limit = s.center.y - s.guard - p.y - a.crown_gap() - 0.04;
            if limit < 0.41 {
                return None;
            }
            if a.form == Kelp && (limit < 1.07 || limit < a.h * 0.28) {
                return None;
            }
            a.r *= limit.min(a.h) / a.h;
            a.h = a.h.min(limit);
        }
    }
    if a.form == Garden {
        a.spread = 1.07 * a.r + 0.24;
    } else if !matches!(a.form, Palm | Meadow | Heath | Kelp) {
        // Do not leave a thin horizontal plate hovering over a steep drop.
        // Taller cups and flatter sand support a wider limestone foothold.
        let capacity = (0.63 + a.h * 0.64) / (1. + 0.49 * a.slope.length());
        a.spread = a.spread.min(capacity.max(a.r * 1.23));
    }
    // A vertical canopy fits next to a lane even when a sphere around
    // the entire stalk would cross it. Cover it by overlapping sections.
    let reserved = if a.form == Kelp && zoned {
        let rows = (a.h / 1.8).ceil().max(1.) as i32;
        let step = a.h / rows as f32;
        let radius = if bank > 0.18 {
            // A slim stand can grow alongside a hull's narrow beam. Use
            // its oriented footprint plus extra clearance for the surge.
            (0.56 * step).hypot(a.spread) + 0.45
        } else {
            step.hypot(a.spread) + 0.26
        };
        let near = forest && super::super::discoveries::reserved(a.center(), a.envelope());
        (0..rows).any(|k| {
            let at = p + Y * step * (k as f32 + 0.5);
            clearance::reserved(at, radius)
                || (near
                    && if bank > 0.18 {
                        super::super::discoveries::bed_reserved(at, radius)
                    } else {
                        super::super::discoveries::reserved(at, radius)
                    })
        })
    } else {
        clearance::reserved(a.center(), a.envelope())
    };
    if reserved {
        // Under a school or near an atlas lane, allow a narrower carpet of
        // grass in the remaining gap rather than leaving the sand bare.
        if wet < 1.2 {
            return None;
        }
        a.form = Meadow;
        a.h = g.range(0.39, 0.75);
        a.r = 1.3 * a.h;
        a.spread = a.r;
        if clearance::reserved(a.center(), a.envelope())
            || nursery.iter().any(|s| a.near_orbit(s.center, s.r, s.guard))
        {
            return None;
        }
    }
    if zoned
        && !(forest && a.form == Kelp)
        && super::super::discoveries::reserved(a.center(), a.envelope())
    {
        return None;
    }
    Some(a)
}

// Broad, weathered limestone shoulders, each with its own fractured edge.
// Shared ridges on neighbouring rings keep the stone continuous.
fn outcrop(m: &mut Mesh, p: Vec3, r: f32, h: f32, phase: f32, c: Vec3, fine: bool) {
    let n = if fine { 19 } else { 8 };
    let rows = if fine { 7 } else { 3 };
    let long = ray(phase);
    let cross = long.cross(Y);
    let foot = m.v(p - Y * 0.55 * h, -Y, c * 0.63, 1., 0.39);
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        let v = t * 2.07 - 0.50;
        let w = v.cos().max(0.).powf(0.54);
        for j in 0..=n {
            let a = TAU * j as f32 / n as f32;
            let d = long * a.cos() + cross * (0.58 * a.sin());
            let lobe = (a * 3. + phase).sin() + 0.6 * (a * 5. - phase + 1.8 * t).cos();
            let l = 0.84 + 0.108 * lobe;
            let q = p + d * (r * w * l) + Y * (h * (v.sin() + 0.16 * w * lobe));
            let k = m.v(
                q,
                (d * w + Y * v.sin()).normalize(),
                c * (0.61 + 0.47 * t + 0.13 * lobe),
                1.,
                0.44 + 0.56 * t,
            );
            if i == 0 && j > 0 {
                m.tri(foot, k - 1, k)
            }
            if i * j > 0 {
                stitch(m, k, n + 1)
            }
        }
    }
}

// Keep a whole plate attached when its lip brushes the swimmer. These two
// spare phase channels on stationary corals store the common hinge and
// radius. Coordinates wrap at 64 m and are unwrapped relative to each
// vertex. Even the broadest plate is well below a half turn. The 24-bit
// integers are exactly representable in the existing f32 vertex format.
// A negative frequency identifies a hinge. Sway, light and the solid
// collision volume are unchanged. See plate_contact in shore.wgsl.
fn plate_hinge(p: Vec3, r: f32) -> [f32; 2] {
    let lane = |x: f32| ((x * 64.).round() as i32 & 4095) as u32;
    let xz = lane(p.x) | (lane(p.z) << 12);
    let y = ((p.y * 64.).round() as i32 & 16383) as u32;
    let span = (r * 64.).round().clamp(1., 1023.) as u32;
    [xz as f32, -((y | (span << 14)) as f32)]
}

#[test]
fn plate_hinge_round_trip_across_tile_and_depth_seams() {
    for p in [
        vec3(-999.99, -6.17, 0.003),
        vec3(-63.998, -121.03, 960.07),
        vec3(1023.96, -0.11, -1024.1),
    ] {
        let [xz, yr] = plate_hinge(p, 2.71);
        let (xz, yr) = (xz as u32, -yr as u32);
        let packed = vec3((xz & 4095) as f32, (yr & 16383) as f32, (xz >> 12) as f32) / 64.;
        let span = vec3(64., 256., 64.);
        for arm in [-2.16, 1.88] {
            let tip = p + vec3(arm, 0.52, -arm);
            let joint = packed + ((tip - packed) / span).round() * span;
            assert!((joint - p).abs().max_element() < 0.008);
        }
        assert!(((yr >> 14) as f32 / 64. - 2.71).abs() < 0.008);
    }
}

// Cup, scroll and table corals grow along a scalloped lip with alternating
// warm and cold living edges and small radial ridges across the upper face.
fn scroll(
    m: &mut Mesh,
    p: Vec3,
    r: f32,
    h: f32,
    a: f32,
    c: Vec3,
    tip: Vec3,
    glow: f32,
    fine: bool,
) {
    // Two rings only a few centimetres apart define a fine luminous
    // living margin around a cupped lip. The radial striations meet the
    // rim instead of filling the whole colony with one emissive colour.
    let n = if fine {
        if r > 0.72 {
            41
        } else {
            24
        }
    } else {
        11
    };
    let rows = if fine { 8 } else { 2 };
    let hinge = plate_hinge(p, r);
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        let (width, lift, normal): (f32, f32, f32) = if fine {
            [
                (0., 0., -1.),
                (0.36, 0.18, -0.85),
                (0.76, 0.52, -0.7),
                (0.976, 0.85, -0.48),
                (1., 0.95, 0.12),
                (0.975, 1., 0.58),
                (0.86, 0.84, 0.83),
                (0.57, 0.66, 0.94),
                (0., 0.41, 1.),
            ][i as usize]
        } else {
            [(0., 0., -1.), (1., 0.97, 0.18), (0., 0.4, 1.)][i as usize]
        };
        for j in 0..=n {
            let b = j as f32 / n as f32 * TAU;
            let d = ray(b);
            let lobes = 2. + ((a * 7.5).sin() * 1.99 + 2.).floor();
            let lobe = (lobes * b + a).sin() + 0.39 * (b * 7. + a * 3.).cos();
            let radial = (b * 11. + a * 4. + 0.65 * width).sin();
            let aspect = 0.82 + 0.175 * (a * 1.73).cos();
            let sway = (b + a * 0.72).sin();
            // Older fans develop bays between growth fronts and a curled
            // calcium lip. Erode inwards to respect the reserved radius.
            let bay = (0.5 + 0.5 * (b * 5. - a * 2.1 + 0.62 * radial).cos()).powi(6);
            let w = width
                * r
                * (0.84 + 0.106 * lobe + 0.024 * radial - 0.134 * bay * width.powi(3))
                * (1. - (1. - aspect) * sway * sway);
            let sculpt = 0.165 * lobe + 0.314 * (b - a).sin() + 0.045 * radial;
            let q = p + d * w + Y * h * (lift + width.powi(2) * sculpt);
            let rim = ramp(0.90, 1., width);
            let stratum = (width * 19. + 0.81 * radial + 1.74 * bay + a).cos() * width;
            let pigment = c
                .lerp(tip, 0.18 * width + 0.71 * rim + 0.087 * stratum)
                .lerp(rgb(0xffffde), rim * (0.25 - 0.19 * bay));
            let color = pigment * (0.51 + 0.49 * lift + 0.121 * radial * width + 0.087 * stratum);
            let k = m.v(
                q,
                (d * width * (1.21 - 1.96 * t) + Y * normal + d.cross(Y) * (radial * width * 0.19))
                    .normalize_or_zero(),
                color,
                CORAL,
                0.7 + 0.3 * lift,
            );
            m.motion([
                0.,
                hinge[0],
                hinge[1],
                glow * (0.16 * width + 0.81 * rim) * (0.94 + 0.06 * radial),
            ]);
            if i * j > 0 {
                stitch(m, k, n + 1)
            }
        }
    }
}

fn fronds(m: &mut Mesh, a: &Patch, fine: bool, phase: f32, g: &mut Rng) {
    let Patch { p, h, r, form, .. } = *a;
    let palm = form == Form::Palm;
    let under = p.y < 0.;
    let mut start = p - Y * 0.085;
    let mut reach = r;
    if palm {
        let lean = ray(phase) * h * 0.13;
        let center = |t: f32| p + Y * h * (0.78 * t - 0.04) + lean * (1.2 * t - 0.2 * t * t);
        pipe(
            m,
            if fine { 8 } else { 4 },
            BARK,
            if fine { 16 } else { 2 },
            |t| {
                (
                    center(t),
                    h * (0.023 - 0.011 * t),
                    rgb(0xa78358) * (0.92 + 0.11 * (t * 39.).cos()),
                    0.84,
                )
            },
        );
        for k in 0..=8 {
            m.block(center(k as f32 / 8.), h * 0.052)
        }
        start = center(1.);
        reach = r * 0.66;
    }
    let mat = if under { KELP } else { LEAF };
    let color = if under {
        rgb([0x51b285, 0x87c877, 0xb4b950, 0x2f967e][g.below(4)])
    } else {
        rgb(0x90c648)
    };
    let base = if under { rgb(0x124c46) } else { rgb(0x184931) };
    let count = if palm { 12 } else { 14 };
    for i in 0..count {
        let t = i as f32 / count as f32;
        let angle = phase + i as f32 * GOLD + g.sym() * 0.21;
        let d = ray(angle);
        let w = ray(angle + FRAC_PI_2);
        let len = reach * g.range(0.73, 1.) * (1. - 0.55 * t * t);
        let rise = if palm {
            (0.90 * t - 0.53) * reach
        } else {
            (0.29 + 0.68 * t) * h
        };
        let delta = d * len + Y * rise;
        let arch = Y * len * if palm { 1.31 } else { 0.84 } - d * len * 0.37;
        let tip = base.lerp(color, 0.46 + 0.54 * t);
        if !fine && i % 2 == 1 {
            continue;
        }
        blade(
            m,
            start,
            delta,
            arch,
            w * len
                * if palm {
                    0.11
                } else if under {
                    0.061
                } else {
                    0.18
                },
            base,
            tip,
            mat,
            0.,
            0.82,
            if fine { 4 } else { 2 },
        );
        if fine && palm {
            for j in 1..9 {
                let t = j as f32 * 0.11;
                let b = start + delta * t + arch * t * (1. - t);
                for sign in [-1., 1.] {
                    let span = len * 0.21 * (PI * t).sin();
                    blade(
                        m,
                        b,
                        (w * sign + d * 0.54 - Y * 0.53) * span,
                        Y * 0.6 * span,
                        d * len * 0.046,
                        tip * 0.86,
                        tip,
                        LEAF,
                        t * 0.41,
                        0.46,
                        1,
                    );
                }
            }
        }
    }
    if palm {
        m.block(start, r * 0.40)
    } else if under {
        m.soft_block(p + Y * h * 0.32, r * 0.54)
    } else {
        m.block(p + Y * h * 0.32, r * 0.54)
    }
}

fn plume(m: &mut Mesh, p: Vec3, r: f32, h: f32, phase: f32, c: Vec3, tip: Vec3, fine: bool) {
    let shade = rgb(0x133d30);
    let spine = |t: f32| p + Y * (h * t) + ray(phase + 4. * t) * r * (0.14 + 0.22 * t) * t;
    pipe(
        m,
        if fine { 5 } else { 3 },
        KELP,
        if fine { 10 } else { 4 },
        |t| (spine(t), r * (0.067 - 0.043 * t), shade.lerp(c, t), 0.7 * t),
    );
    let n = if fine { 15 } else { 5 };
    for j in 0..n {
        let f = j as f32 / n as f32;
        let t = 0.035 + f * 0.82;
        let d = ray(phase + GOLD * j as f32);
        let k = (PI * (0.18 + f * 0.75)).sin();
        let blade_len = (0.25 * h).min(1.28) * k;
        let side = d.cross(Y);
        blade(
            m,
            spine(t),
            d * (k * 0.59 * r) + Y * blade_len,
            -d * r * 0.75 + side * 0.44 * r,
            side * r * 0.119,
            shade.lerp(c, t),
            c.lerp(tip, t * 0.52),
            KELP,
            t * 0.7,
            0.5,
            if fine { 4 } else { 2 },
        );
    }
}

fn foot_shear(d: Vec3, slope: Vec3, height: f32) -> (f32, f32) {
    let taper = (1. - (d.y / height).clamp(0., 1.)).powi(2);
    let offset = slope.dot(d).clamp(-0.19 * height, 0.18 * height) * taper;
    (offset, taper)
}

// The canopy uses the negative half of motion.w for the stipe joint.
// Keep all vertices on a blade, including the float, on the same hinge.
// Offsets use 8 bits per axis at 1/32 m. Heights wrap every eight metres
// and decode to the closest turn because each leaf is shorter than 4 m.
pub(super) fn kelp_hinge(m: &mut Mesh, first: usize, root: Vec3, joint: Vec3) {
    let horizontal = |v: f32| (v * 32. + 128.).round().clamp(0., 255.) as u32;
    let x = horizontal(joint.x - root.x);
    let z = horizontal(joint.z - root.z);
    let y = (joint.y * 32.).round() as i32 as u32 & 255;
    let code = -((1 + x + (z << 8) + (y << 16)) as f32);
    for v in &mut m.vtx[first..] {
        v.motion[3] = code;
    }
}

// A thicket grows from a single holdfast. Mature fronds roll over near
// the surface, trailing in a common current. Only the crown spreads out
// horizontally, so a swimmer looking through the stipes can see the next
// stand. Coarse and fine levels have identical frond and blade poses.
fn thicket(
    m: &mut Mesh,
    p: Vec3,
    slope: Vec3,
    r: f32,
    h: f32,
    phase: f32,
    grove: ecology::Grove,
    g: &mut Rng,
    fine: bool,
) {
    let along = ray(grove.flow);
    let across = along.cross(Y);
    let umber = rgb(0x392610);
    let bronze = rgb([0xd39332, 0xb9ad46, 0x8b9a46][grove.tone])
        .lerp(rgb(0xfad864), 0.54 * grove.stand.crown);
    let olive = rgb([0x765120, 0x646c28, 0x486a3b][grove.tone])
        .lerp(rgb(0x1c7151), 0.56 * grove.stand.crown)
        .lerp(rgb(0xb35227), 0.43 * grove.stand.roots);
    let old = rgb(0xcd8d39);
    let mature = ramp(1.6, 6.8, h);
    let horizon = ramp(3., 0.78, -p.y - h);
    // Pack the joint at its final height. Near a steep bank even a low
    // blade should follow exactly the same bend as its supporting stipe.
    let hinge = |joint: Vec3| {
        let d = joint - p;
        let (offset, _) = foot_shear(d, slope, h);
        joint.with_y(p.y + (d.y + offset).max(-0.079 * h))
    };
    // Local beds of old growth. Spawn extra stipes from the same anchored
    // holdfast, leaving swimming channels and the understory open.
    let thick = forest::thicket(world::active().seed, p, grove.stand);
    let stems = if h > 2.8 {
        2 + usize::from(g.chance(0.16 + 0.33 * grove.cover))
            + (thick * 4.67 + 3. * thick.powi(3)) as usize
    } else {
        1
    };
    if fine && thick > 0.55 && h > 3.5 && std::env::var_os("MOONVEIL_KELP_LOG").is_some() {
        eprintln!("Thicket {} {} {} {} {} {}", p.x, p.y, p.z, h, r, stems);
    }
    // The haptera are rope-like branches clasping the substrate. Blades at
    // their base trap smaller red algae. No conical rock under every plant.
    let foot_start = m.vtx.len();
    forest::holdfast(m, p, slope, r, h, phase, grove.stand, fine);
    let tufts = 4 + g.below(14);
    for i in 0..tufts {
        let dir = ray(phase + GOLD * i as f32 + g.sym() * 0.45);
        let lateral = dir.cross(Y);
        let curl = g.range(0.22, 0.58) * r;
        let climb = (0.46 * h).min(r) * g.range(0.11, 0.62);
        let tint = if g.chance(0.26) { rgb(0xa0472c) } else { olive };
        let extent = g.range(0.027, 0.085) * r;
        if fine && i < 7 {
            pipe(m, 4, KELP, 4, |t| {
                let offset = dir * (curl * t * 0.82) + lateral * (curl * (8. * t).sin() * 0.076);
                (
                    p + offset + Y * (0.091 - t * t * 0.164),
                    r * (0.026 - 0.021 * t),
                    umber.lerp(olive, t * 0.47),
                    0.,
                )
            });
        }
        if fine || i < 4 {
            blade(
                m,
                p - Y * 0.076 + dir * (curl * 0.12),
                dir * curl + Y * climb + along * 0.32 * curl,
                (Y - dir) * climb + lateral * 0.43 * curl,
                lateral * extent,
                umber,
                tint,
                KELP,
                0.,
                0.31,
                if fine { 5 } else { 2 },
            );
        }
    }
    if fine && grove.cover > 0.28 {
        // Low recruits share a holdfast and trail down-current in its lee.
        // Use the patch phase rather than consuming parent stipe randomness.
        let root_height = r.min(h * 0.49);
        for j in 0..(3. + 5. * grove.cover) as usize {
            let a = phase + GOLD * j as f32;
            let d = ray(a);
            let fall = 0.34 + 0.27 * (a * 1.7).cos();
            let arc = along * r * 0.38 + d * r * 0.44 + Y * root_height * (0.23 + fall);
            let start = p + d * 0.22 * r - Y * 0.078;
            let tip = olive.lerp(old, 0.31 + 0.27 * a.sin());
            blade(
                m,
                start,
                arc,
                (Y - d) * root_height,
                d.cross(Y) * 0.062 * r,
                umber,
                tip,
                KELP,
                0.,
                0.56,
                6,
            );
        }
    }
    // Recruits stay low when a diver pushes past their parent stipe.
    // The immobile root fibres have zero flex.
    for v in &mut m.vtx[foot_start..] {
        v.motion[3] = (0.63 * r).min(0.48 * h).clamp(0.09, 0.96);
    }
    // Recruits and the attached holdfast survive a harvest. The address
    // and centreline come from the same primary stem at either mesh tier.
    let harvest_start = m.vtx.len();
    let mut guide = [p; 2];
    for j in 0..stems {
        let a = phase + GOLD * j as f32;
        let s = ray(a);
        let size = if j == 0 {
            1.
        } else if j >= 2 && thick > 0.29 {
            g.range(0.54 + 0.17 * thick, 0.985)
        } else {
            g.range(0.27, 0.90)
        };
        let length = h * size;
        let lean = grove.flow + g.sym() * (0.37 + 0.52 * thick);
        let canopy = if j == 0 {
            horizon
        } else {
            horizon * size.powi(3)
        };
        let drag = g.range(0.29, 0.69);
        let frequency = g.range(5.2, 10.5);
        let drift = g.range(0.09, 0.31);
        let spine = |t: f32| {
            let yaw = (frequency * t + a).sin() * drift + 0.07 * (13.1 * t - a).cos();
            let surge = (0.18 + 0.14 * mature) * (5.9 * t - 0.39 * a).sin();
            let sweep = drag * t + surge * t.sqrt() + 0.29 * canopy * t.powi(6);
            let offset =
                s * (0.015 + (0.21 + 0.26 * thick) * t) + across * (t.sqrt() * yaw) + along * sweep;
            let rise = t + 0.56 * canopy * t.powi(4) * (1. - t);
            p + Y * (length * rise - 0.065) + r * offset.clamp_length_max(0.94)
        };
        if j == 0 {
            guide = [hinge(spine(0.5)), hinge(spine(1.))];
        }
        // Wildlife respects the curved stipe. Swimmers can part the blades.
        let span = (0.39 * r).max(0.25);
        let count = (length / span).ceil().max(2.) as i32;
        for step in 0..count {
            m.soft_block(spine((step as f32 + 0.5) / count as f32), span);
        }
        let pigment = olive.lerp(bronze, g.range(0.20, 0.90));
        let width = (0.014 + 0.009 * mature) * size;
        // Keep the stem attached at the shoulder of a bend, even on the
        // long, surface-reaching plants.
        let sections = (12. + mature * 14.).max((length * 2.9).ceil()) as u32;
        pipe(
            m,
            if fine { 5 } else { 3 },
            KELP,
            if fine { sections } else { 5 },
            |t| {
                (
                    spine(t),
                    width * (1.31 - 0.78 * t),
                    umber.lerp(pigment, t),
                    t * 0.71,
                )
            },
        );
        let leaves = (5. + mature * 8. + 3. * grove.cover + 5. * thick) as usize + g.below(6);
        let inclination = g.range(-0.19, 0.76);
        let bare = g.range(0.026, 0.19);
        let orientation = g.range(0.37, 0.81);
        for k in 0..leaves {
            let f = (k as f32 + g.range(0.10, 0.96)) / leaves as f32;
            let t = bare + (0.96 - bare) * (1. - (1. - f).powf(1.28));
            let phi = a + GOLD * k as f32 + g.sym() * 1.19;
            let sweep = ramp(0.41, 1., t) * canopy;
            let d = ray(phi)
                .lerp(ray(lean), orientation + (0.95 - orientation) * sweep)
                .normalize_or_zero();
            let side = d.cross(Y);
            let arc = (f * 2.37 + 0.46).sin();
            let b = spine(t);
            let clearance = (1.46 * r - (b - p).with_y(0.).length()).max(0.2 * r);
            let reach = (r * (0.48 + 0.38 * arc + 0.14 * sweep) * g.range(0.56, 1.16))
                .min(clearance * 0.87);
            let ceiling = (length - (b.y - p.y)).max(0.);
            let rise = (reach * (inclination + g.sym() * 0.36) + g.range(0.05, 0.19))
                .clamp(-0.6 * length * t, ceiling * 0.54);
            let bend = (ceiling * 0.98).min(g.range(0.29, 1.32) * reach);
            let arch = Y * bend + side * (g.sym() * 0.96 * reach) - d * (0.41 * reach);
            let target = d * reach + Y * rise;
            let blade_width =
                1. + 0.56 * thick + 0.37 * grove.stand.crown + 0.22 * grove.stand.roots;
            let span = side * (reach * g.range(0.046, 0.124) * blade_width).min(ceiling * 0.24);
            let low = umber.lerp(olive, 0.28 + 0.44 * t);
            let tip = pigment.lerp(old, (0.07 + 0.25 * t) * g.f32()) * g.range(0.80, 1.14);
            if !fine && k % 2 != 0 {
                continue;
            }
            let joint = b + target * 0.09;
            let first = m.vtx.len();
            if fine && j == 0 {
                // Small bronze air bladders at the base of mature blades.
                pipe(m, 7, KELP, 6, |u| {
                    (
                        b.lerp(joint, u),
                        reach * (0.014 + 0.028 * (PI * u).sin()),
                        low.lerp(bronze, u),
                        t * 0.71,
                    )
                });
                ribbon(
                    m,
                    joint,
                    target * 0.91,
                    arch,
                    span,
                    phi,
                    low,
                    tip,
                    t * 0.71,
                    0.22,
                    if k % 3 == 0 { 15 } else { 11 },
                );
            } else {
                blade(
                    m,
                    b,
                    target,
                    arch,
                    span,
                    low,
                    tip,
                    KELP,
                    t * 0.71,
                    0.22,
                    if fine { 8 } else { 2 },
                );
            }
            kelp_hinge(m, first, p, hinge(b));
        }
        // A tuft of young blades emerges at the tip, pointing down-current.
        // Keep the upper edge below the wave trough, even at full sway.
        for k in 0..if fine { 4 } else { 2 } {
            let d = ray(lean + 0.55 * (k as f32 - 1.5));
            let u = 1. - 0.041 * k as f32;
            let start = spine(u);
            let span = r * (0.32 + 0.14 * canopy + 0.061 * (a + k as f32 * 3.9).sin());
            let reach = d * span + Y * (0.61 * (spine(1.).y - start.y) - 0.079 * span);
            let arch = d.cross(Y) * 0.69 * span - Y * 0.13 * span;
            let first = m.vtx.len();
            blade(
                m,
                start,
                reach,
                arch,
                d.cross(Y) * 0.087 * span,
                olive,
                bronze,
                KELP,
                u * 0.71,
                0.24,
                if fine { 7 } else { 2 },
            );
            kelp_hinge(m, first, p, hinge(start));
        }
        if j == 0 && h > 3.4 && grove.stand.crown > 0.4 {
            let t = 0.922 + 0.019 * (a * 5.71).sin();
            forest::raft(m, p, spine(t), r, h, lean, a, t * 0.71, fine);
        }
    }
    crate::island::salvage::kelp(m, p, guide, r, harvest_start);
}

fn grow(m: &mut Mesh, a: &Patch, fine: bool) {
    use Form::*;
    let Patch {
        p,
        seed,
        bed,
        form,
        h,
        r,
        ..
    } = *a;
    let mut g = Rng::new(seed ^ 0x2ae7);
    let (mut c, mut tip, mut lit) = colonies::hues(bed, &mut g);
    let mut phase = g.f32() * TAU;
    if let Some(f) = a.colony {
        let mut origin = Rng::new(world::key(
            world::active().seed,
            GROWTH,
            bed as i32,
            f.tone as i32,
            0xab,
        ));
        let (hue, lip, _) = colonies::hues(bed, &mut origin);
        c = c.lerp(hue, 0.58);
        tip = tip.lerp(lip, 0.49);
        lit *= f.glow;
        phase = f.flow + (phase - PI) * 0.29;
    }
    if let Some(cell) = a.colony {
        // Pigment is inherited within a colony. Ambient light then falls
        // across separate lavender, indigo and rose gardens in Moonveil.
        if bed == 0 {
            let shade = rgb([0x503294, 0x415fc5, 0x95317c][cell.tone]);
            let lamp = rgb([0xd3a1ff, 0x68fff4, 0xff9ad3][cell.tone]);
            c = c.lerp(shade, 0.69);
            tip = tip.lerp(lamp, 0.69);
            lit = (lit * 1.21).min(1.13);
        }
        if bed == 5 {
            lit = (lit * 1.12).min(1.12);
        }
    }
    if matches!(form, Palm | Heath | Meadow) {
        if bed == 1 && form == Heath && fine && a.colony.is_some() {
            // Group smaller ferns around a taller stem, following the
            // slope of the actual bank rather than a flat ground plane.
            let wind = ray(phase);
            if p.y > 1.24 && h > 1.42 && g.chance(0.57) {
                screw_pine(m, p, wind, h, &mut g);
            } else {
                tuft(m, p, h * 0.71, &mut g);
            }
            for j in 0..3 {
                let at = p + ray(phase + GOLD * j as f32) * r * g.range(0.36, 0.89);
                let (root, up) = terrain::bed_contact(at.x, at.z);
                if up.y > 0.64 && root.y > 0.78 && (p.y - root.y).abs() < h * 0.43 {
                    tuft(m, root, h * g.range(0.28, 0.51), &mut g);
                }
            }
            m.block(p + Y * h * 0.32, r * 0.54);
            return;
        }
        if bed == 1 && form == Palm && fine && a.colony.is_some() {
            let lean = a.slope.normalize_or_zero() * -0.22 + ray(phase) * 0.13;
            palm(m, p, h * 0.84, lean, &mut g);
            if std::env::var_os("MOONVEIL_GARDEN_LOG").is_some() {
                eprintln!("Palm {} {} {} {h}", p.x, p.y, p.z);
            }
            for k in 0..4 + g.below(6) {
                let dir = ray(k as f32 * GOLD + phase);
                let off = p + dir * g.range(0.48, 2.27);
                let (root, up) = terrain::bed_contact(off.x, off.z);
                if up.y < 0.73 || root.y < 0.61 || (root.y - p.y).abs() > 0.91 {
                    continue;
                }
                if k == 0 && p.y > 1.1 && g.chance(0.25) {
                    palm(m, root, h * 0.62, dir * 0.35, &mut g);
                } else if k == 2 && root.y > 0.84 {
                    let mut pine = Rng::new(seed ^ 0x7374616e64);
                    screw_pine(m, root, dir, pine.range(1.61, 3.12), &mut pine);
                } else {
                    tuft(m, root, g.range(0.28, 1.48) * root.y.min(1.14), &mut g)
                }
            }
            return;
        }
        if fine || form != Meadow {
            fronds(m, a, fine, phase, &mut g)
        } else {
            m.soft_block(p + Y * h * 0.32, r * 0.54)
        }
        return;
    }
    if form == Garden {
        gardens::grow(m, a, fine, phase);
        return;
    }
    // Wide shelves in wave-exposed shallows break at their outer lip.
    // Let the height and the physical stem follow the same growth curve.
    // Keep the larger site reservation so that more plants do not rush
    // into the new gaps. The mid-water lane remains open on both LODs.
    let (r, h) = if a.colony.is_some() && matches!(form, Flute | Smoker | Crown | Table) {
        let tall = ramp(1.05, 2.44, r);
        let wash = ramp(35., 5., -p.y);
        let exposure = 0.61 + 0.39 * wash;
        let wind = 0.92 + 0.08 * (phase * 2.61).sin();
        let damage = match form {
            Smoker | Flute => tall * exposure * wind,
            _ => (0.67 * tall + 0.33 * wash * ramp(0.93, 1.56, r)) * wind,
        };
        (r * (1. - damage * 0.45), h * (1. - damage * 0.37))
    } else {
        (r, h)
    };
    let stone = rgb([
        0x585474, 0xb69f86, 0x79715b, 0x51434a, 0x6f888f, 0x3b455d, 0x9d8a74,
    ][bed]);
    let shoulder = if form == Kelp {
        0.
    } else {
        (h * g.range(0.09, 0.245)).min(a.spread * 0.36)
    };
    // The prevailing strike ties neighbouring colonies together. Broken
    // limestone flanks reach out along the slope and collect small fans.
    let strike = if a.slope.length_squared() > 0.08 {
        a.slope.z.atan2(a.slope.x) + FRAC_PI_2 + phase.sin() * 0.23
    } else {
        phase.sin() * 0.41 + 0.65 + (p.z * 0.094 + p.x * 0.051).sin()
    };
    let mut reach = a.spread * if form == Kelp { 0.44 } else { 0.95 };
    if form != Kelp && a.colony.is_some() {
        // A broad footing cannot bridge over a gap on the other side of
        // a knoll. Measure both ends of each axis on the final bed before
        // growing the side shoulders. Leave space for the tapered margin.
        let long = ray(strike);
        let short = long.cross(Y) * 0.63;
        let max_gap = (0.42 * shoulder).clamp(0.07, 0.34);
        for d in [long, -long, short, -short] {
            for _ in 0..3 {
                let probe = p + reach * 0.86 * d;
                let foot = terrain::bed_contact(probe.x, probe.z).0;
                let expected = p.y + a.slope.dot(probe - p).clamp(-0.17 * h, 0.16 * h);
                if expected - foot.y <= max_gap {
                    break;
                }
                reach *= 0.74;
            }
        }
        reach = reach.max(a.r * 0.38);
    }
    let rock = stone
        .lerp(rgb(0x537972), 0.23 + 0.18 * phase.cos())
        .lerp(c, 0.17);
    if form != Kelp {
        outcrop(
            m,
            p - Y * shoulder * 0.43,
            reach,
            shoulder,
            strike,
            rock,
            fine,
        );
        m.block(p, (shoulder * 0.84).min(r * 0.67));
    }
    if fine && form != Kelp {
        // Encrusting recruits spread sideways over the exposed shoulder.
        // Start each fan inside the rock so there are no floating roots.
        if a.colony.is_some() && shoulder > 0.13 {
            let mut recruits = Rng::new(seed ^ 0x4b1a);
            for k in 0..2 + recruits.below(4) {
                let angle = strike + k as f32 * GOLD + recruits.sym() * 0.52;
                let d = ray(angle);
                let origin = p + d * reach * recruits.range(0.17, 0.34);
                let extent = shoulder * recruits.range(0.37, 1.09);
                let hue = c.lerp(tip, recruits.range(0.15, 0.65));
                for n in 0..4 + recruits.below(5) {
                    let b = angle + n as f32 * GOLD;
                    let spread = d * reach * 0.22 + ray(b) * extent * 0.63;
                    let lift = Y * (0.25 * shoulder + extent * recruits.range(0.46, 0.88));
                    blade(
                        m,
                        origin,
                        spread + lift,
                        Y * extent * 0.64,
                        ray(b).cross(Y) * extent * 0.17,
                        rock,
                        hue,
                        KELP,
                        0.,
                        0.28,
                        4,
                    );
                }
            }
        }
        let mut side = Rng::new(seed ^ 0x9c87);
        for sign in [-1., 1.] {
            if sign > 0. && side.chance(a.colony.map_or(0.32, |f| 0.86 - 0.73 * f.age)) {
                continue;
            }
            if sign < 0.
                && a.colony
                    .is_some_and(|f| side.chance(0.39 - 0.36 * f.canopy))
            {
                continue;
            }
            let angle = strike + if sign < 0. { PI } else { 0. } + side.sym() * 0.64;
            let d = ray(angle);
            let b = p + d * reach * 0.42;
            let foot = b - Y * shoulder * 0.38;
            let rise = shoulder * side.range(0.58, 1.03);
            outcrop(
                m,
                foot,
                reach * 0.45,
                rise,
                angle + 0.55,
                rock * side.range(0.82, 1.17),
                fine && rise > 0.22,
            );
            let (tint, lip, light) = colonies::hues(bed, &mut side);
            let base = foot + Y * rise * 0.65;
            let ht = (0.49 * h).min(reach * 0.62);
            if let Some(f) = a.colony {
                if sign < 0. && f.age > 0.52 && ht > 0.78 && side.chance(0.3) {
                    // At 47% of the reach, this crown has at most another
                    // 40% of the reach, and stays below the main canopy.
                    let span = (ht * 0.85).min(0.41 * h);
                    colonies::companion(
                        m,
                        bed,
                        base - Y * (0.08 * rise),
                        span,
                        angle,
                        f.family,
                        &mut side,
                    );
                    m.block(base + Y * (span * 0.36), span * 0.61);
                    continue;
                }
            }
            match side.below(4) {
                0 => {
                    for j in 0..3 {
                        let f = j as f32 * 0.33;
                        let where_at = base + d * (reach * 0.15 * f);
                        scroll(
                            m,
                            where_at,
                            reach * (0.28 - 0.074 * f),
                            ht * (0.41 + 0.45 * f),
                            angle + 6. * f,
                            tint,
                            lip,
                            light,
                            false,
                        );
                    }
                }
                1 => {
                    for j in 0..7 {
                        let dir = ray(angle + j as f32 * GOLD);
                        let end = base + dir * (reach * 0.17) + Y * ht * side.range(0.51, 1.);
                        let w = ht * 0.083;
                        twig(m, base, end, w, w * 0.39, tint * 0.63, lip, CORAL);
                        for v in m.vtx.iter_mut().rev().take(6) {
                            v.motion[3] = light
                        }
                    }
                }
                _ => {
                    for j in 0..7 {
                        let dir = ray(angle + j as f32 * GOLD);
                        let lift = ht * side.range(0.46, 1.);
                        blade(
                            m,
                            base,
                            dir * reach * 0.23 + Y * lift,
                            (Y - dir) * lift * 0.82,
                            dir.cross(Y) * reach * 0.048,
                            rgb(0x165140),
                            tint.lerp(lip, 0.42),
                            KELP,
                            0.,
                            0.8,
                            3,
                        );
                    }
                }
            }
        }
    }
    let neck = p + Y * (shoulder * 0.28);
    let stem = h - 0.28 * shoulder;
    if let (Kelp, Some(grove)) = (form, a.colony) {
        thicket(m, neck, a.slope, r, stem, phase, grove, &mut g, fine);
        return;
    }
    // Deep-water suspension feeders form low spreading gardens on
    // exposed ridges. Limit the tallest rigid fans, including the actual
    // branches and their core. Keep the full site reserved for wildlife.
    let (stem, r) = if a.colony.is_some() && form == Bough {
        let exposure = ramp(58., 94., -p.y);
        let tall = (stem - 2.45).max(0.);
        let length = stem - exposure * tall * (1. - 1. / (1. + tall * 1.17));
        let reach = r * (1. - 0.29 * exposure * ramp(1.15, 2.52, r));
        (length, reach)
    } else {
        (stem, r)
    };
    let span = if form == Kelp { 0.37 * r } else { 0.52 * r };
    let n = (stem / (span * 0.92)).ceil().max(1.) as i32;
    for j in 0..n {
        let center = neck + Y * stem * ((j as f32 + 0.5) / n as f32);
        // A plate's reserve runs to the full colony height, even though
        // the stem ends at 56–68% and the lip only covers one side.
        // Fish and new growth should avoid that entire space. The swimmer
        // uses the solid footing and the voxelized stem and dish triangles
        // in clearance::layer, including the space between adjacent tiers.
        if form == Kelp || (a.colony.is_some() && matches!(form, Table | Crown)) {
            m.soft_block(center, span);
        } else {
            m.block(center, span);
        }
    }
    if !fine && h < 1.55 {
        return;
    }
    if fine && h > 1.4 && a.colony.is_some() && form == Bough && matches!(bed, 0 | 1 | 4 | 5) {
        let mut lace = Rng::new(seed ^ 0xcaf3);
        if lace.chance(if bed == 0 { 0.73 } else { 0.31 }) {
            // Actual forked branching and anastomosing veins on larger
            // gorgonians. These are grown along the predominant current.
            let fan_height = (stem * 0.85).min(r * 2.25);
            let w = ray(phase + FRAC_PI_2) * r * 0.79;
            fan(
                m,
                neck,
                Y * fan_height,
                w,
                c,
                tip,
                bed == 0 || bed == 5,
                &mut lace,
            );
            return;
        }
    }
    match form {
        Kelp => {
            let harvest_start = m.vtx.len();
            let gold = rgb([0x9ca139, 0xcd9035, 0x579947, 0x668836][g.below(4)]);
            plume(m, neck, r, stem, phase, gold, tip, fine);
            if fine {
                plume(
                    m,
                    neck + ray(phase) * r * 0.21,
                    r * 0.63,
                    stem * 0.63,
                    phase + 1.8,
                    gold * 0.76,
                    tip,
                    fine,
                );
            }
            crate::island::salvage::kelp(
                m,
                p,
                [p + Y * (stem * 0.5), p + Y * stem],
                r,
                harvest_start,
            );
        }
        Table | Crown => {
            let rows = if let Some(f) = a.colony {
                let growth = (f.age * 2.1 + g.f32() * 2.).floor() as i32;
                if form == Table {
                    2 + growth.min(2)
                } else {
                    3 + growth
                }
            } else if form == Table {
                3
            } else {
                5
            };
            let lean = ray(phase) * r * g.range(0.19, 0.42);
            let twine = ray(phase + FRAC_PI_2) * r * 0.16;
            let lift = if form == Table { 0.56 } else { 0.68 };
            let stalk = |t: f32| neck + Y * stem * t * lift + lean * t + twine * (t * 5.93).sin();
            pipe(
                m,
                if fine { 6 } else { 3 },
                CORAL,
                if fine { 11 } else { 4 },
                |t| {
                    (
                        stalk(t),
                        r * (0.16 - 0.11 * t + 0.015 * (t * 16. + phase).cos()),
                        stone.lerp(c, 0.37 + 0.56 * t),
                        0.87,
                    )
                },
            );
            for j in 0..rows {
                let t = j as f32 / (rows - 1) as f32;
                let b = phase + j as f32 * GOLD + g.sym() * 0.34;
                let level = (0.021 + 0.817 * t + g.sym() * 0.084).clamp(0.012, 0.92);
                let base = stalk(level) + ray(b) * r * g.range(0.048, 0.17);
                let w = r * (0.84 + 0.19 * (PI * t).sin() - 0.17 * t) * g.range(0.65, 1.00);
                if fine && j > 0 && stem > 1.06 {
                    // Small off-axis shelves follow the older trunk, coupling
                    // the tier above to the lower plates through the fork.
                    let joint = stalk((level - 0.47 / rows as f32).max(0.));
                    let dir = ray(b + GOLD);
                    let wedge = joint + dir * w * 0.29;
                    twig(m, joint, wedge, r * 0.072, r * 0.044, c * 0.81, c, CORAL);
                    scroll(
                        m,
                        wedge,
                        w * 0.52,
                        stem * 0.089,
                        b + GOLD,
                        c,
                        tip,
                        lit * 0.75,
                        false,
                    );
                }
                if fine || j == 0 || j == rows - 1 {
                    scroll(
                        m,
                        base,
                        w,
                        // The lip can rise another 62% above the dish.
                        // Keep the highest ruffles below the reserved roof.
                        stem * g.range(0.09, 0.18).min(if a.colony.is_some() {
                            (1. - 0.86 * (0.02 + 0.91 * t)) / 1.63
                        } else {
                            1.
                        }),
                        b,
                        c.lerp(tip, 0.2 * t),
                        tip,
                        lit,
                        fine,
                    );
                }
            }
        }
        Flute | Smoker => {
            let vent = form == Smoker;
            let mut motes = Rng::new(seed ^ 0xcc87);
            let count = if let Some(f) = a.colony {
                3 + (f.age * 3.9).floor() as usize + g.below(4)
            } else {
                7
            };
            for j in 0..if fine { count } else { 3 } {
                let t = j as f32 / count as f32;
                let k = ray(phase + j as f32 * GOLD) * r * t.sqrt();
                let height = stem * (1. - 0.45 * t) * g.range(0.64, 1.);
                let foot = neck + k * 0.36 - Y * 0.09 * shoulder;
                let width = r * (0.24 - 0.11 * t);
                let wall = if vent { stone.lerp(c, 0.19) } else { c };
                let q = foot + Y * height + k * 0.41;
                // Continue the walls around the lip and down into a recessed
                // throat. One continuous strip also keeps the opening watertight.
                let n = if fine {
                    if width > 0.13 {
                        28
                    } else {
                        18
                    }
                } else {
                    7
                };
                for row in 0..7 {
                    if !fine && !matches!(row, 0 | 3 | 6) {
                        continue;
                    }
                    let u = [0., 0.48, 0.88, 1., 1.025, 0.87, 0.81][row];
                    let w = if vent {
                        [1.27, 0.95, 0.72, 0.82, 0.53, 0.38, 0.][row]
                    } else {
                        [0.65, 0.74, 1.06, 1.14, 0.91, 0.68, 0.][row]
                    };
                    let hue = [
                        wall * 0.58,
                        wall,
                        wall.lerp(tip, 0.31),
                        tip,
                        tip,
                        c * 0.51,
                        rgb(0x251631),
                    ][row];
                    for i in 0..=n {
                        let a = TAU * i as f32 / n as f32;
                        let d = ray(a);
                        let crest = phase + j as f32 * GOLD;
                        let groove = (a * 3. + crest + u * 0.7).sin()
                            + 0.47 * (a * 5. + crest - u * 2.7).sin()
                            + 0.095 * (a * 11. - u * 1.7).cos();
                        let bow = (q - foot).cross(Y).normalize_or_zero()
                            * width
                            * (0.54 + phase.sin() * 0.38);
                        let pos = foot.lerp(q, u)
                            + bow * u * (1. - u)
                            + width * (w * d * (1. + 0.093 * groove) + Y * u * w * 0.16 * groove);
                        let normal = match row {
                            0..=2 => d,
                            3 => (d + Y).normalize(),
                            4 => (Y - d).normalize(),
                            5 => -d,
                            _ => Y,
                        };
                        let fluting = (a * 9. + crest - 1.72 * u).sin();
                        let normal =
                            (normal + d.cross(Y) * (0.14 * fluting * w)).normalize_or_zero();
                        let encrusted = 0.5 + 0.5 * (a * 4. - crest + u * 2.7).sin();
                        let color = hue.lerp(
                            rgb(0xffefad),
                            if vent {
                                0.
                            } else {
                                (0.075 + 0.26 * encrusted) * (w * 0.92).min(1.) * u.powi(5)
                            },
                        ) * (1. + w * (0.12 * groove + 0.094 * fluting));
                        let mat = if vent { CORAL } else { colonies::tissue(5) };
                        let k = m.v(pos, normal, color, mat, 0.62 + 0.34 * u);
                        if vent && (row == 3 || row == 4) {
                            m.vtx.last_mut().unwrap().mat = LIGHT;
                        } else if row == 3 || row == 4 {
                            m.motion([0., 0., 0., lit])
                        } else if vent && row >= 2 {
                            m.motion([0., 0., 0., 0.81])
                        }
                        if i * row > 0 {
                            stitch(m, k, (n + 1) as u32)
                        }
                    }
                }
                if fine {
                    if j == 0 && (vent || bed == 5) && motes.chance(if vent { 0.7 } else { 0.22 }) {
                        sparks(m, q, height.min((-q.y - 0.42).max(0.)), tip, &mut motes, 2)
                    }
                }
            }
        }
        Bough => {
            // Stout common axis and alternately forked branches form a
            // flattened sea fan, with a band of pale tips on the growing edge.
            let first = m.vtx.len();
            let normal = ray(phase);
            let broad = normal.cross(Y);
            let start = neck - Y * 0.1 * shoulder;
            let branches = if a.colony.is_some() {
                2 + g.below(4) as i32
            } else {
                3
            };
            let mut prior_arm: Option<(Vec3, Vec3)> = None;
            for j in -branches..=branches {
                if !fine && j % 2 != 0 {
                    continue;
                }
                let t = j as f32 / branches as f32;
                let variance = if a.colony.is_some() {
                    g.range(0.76, 1.)
                } else {
                    1.
                };
                let d = broad * t * r * 0.77 + normal * 0.11 * r * (4. * t).sin();
                let last = start + d + Y * stem * (1. - 0.33 * t * t) * variance;
                let joint = start.lerp(last, 0.53) - d * 0.2;
                let width = (r * 0.068).min(0.103);
                twig(m, start, joint, width * 1.51, width, c * 0.63, c, CORAL);
                twig(m, joint, last, width, 0.39 * width, c, tip, CORAL);
                if fine {
                    // Trabeculae across the web. These share the branch
                    // hinge at both ends. Reuse the silhouette's random
                    // draws even when a fork is replaced with a bridge.
                    for b in 0..5 {
                        let t = b as f32 * 0.14 + 0.12;
                        let q = joint.lerp(last, t);
                        let sign = if b % 2 == 0 { 1. } else { -1. };
                        let variation = g.sym();
                        if let Some((a, z)) = prior_arm {
                            if (b == 1 || b == 3 || (b == 2 && variation > 0.23))
                                && variation > -0.84
                            {
                                let to = a.lerp(z, t + variation * 0.114 + 0.062);
                                let bow = (normal * variation - Y * 0.65) * r * 0.085;
                                pipe(m, 3, CORAL, 2, |s| {
                                    let belly = s * (1. - s);
                                    (
                                        q.lerp(to, s) + bow * belly,
                                        width * (0.44 - 0.86 * belly),
                                        c.lerp(tip, 0.14 * t + 0.88 * belly),
                                        0.67 + 0.71 * belly,
                                    )
                                });
                                continue;
                            }
                        }
                        let end = q
                            + broad * r * (0.096 + 0.015 * variation) * sign
                            + normal * r * variation * 0.12
                            + Y * (0.096 + 0.014 * variation) * stem;
                        if b >= 2 && variation > 0.09 {
                            let hue = c.lerp(tip, 0.32);
                            let fork = q.lerp(end, 0.48);
                            let bud =
                                end - broad * sign * r * 0.081 + normal * variation * r * 0.041;
                            pipe(m, 4, CORAL, 1, |s| {
                                (
                                    fork.lerp(bud, s),
                                    width * (0.38 - 0.19 * s),
                                    hue.lerp(tip, s),
                                    0.8 + 0.2 * s,
                                )
                            });
                        }
                        twig(
                            m,
                            q,
                            end,
                            width * 0.59,
                            width * 0.18,
                            c.lerp(tip, t * 0.47),
                            tip,
                            CORAL,
                        );
                        // Only the newest growth fluoresces. The six vertices
                        // are the final ring and cap of the five-sided twig.
                        for v in m.vtx.iter_mut().rev().take(6) {
                            v.motion[3] = lit;
                        }
                    }
                    prior_arm = Some((joint, last));
                }
            }
            // All neighbouring branches sample the same flex at a joint.
            let reach = (0.114 * stem).min(0.26);
            for v in &mut m.vtx[first..] {
                let t = ((v.p[1] - start.y) / stem.max(0.01)).clamp(0., 1.);
                v.mat = colonies::tissue(2);
                v.motion = [reach * t * t, phase, 1.08, v.motion[3]];
            }
        }
        _ => {}
    }
    if fine {
        // Long tapered blades growing over the exposed limestone edges.
        let base = rgb(0x1d604b).lerp(c, 0.33);
        let count = if a.colony.is_some() {
            3 + g.below(12)
        } else {
            9
        };
        for j in 0..count {
            let b = phase + GOLD * j as f32;
            let d = ray(b);
            let q = p + d * reach * 0.26 - Y * shoulder * 0.12;
            let len = h.min(1.9) * g.range(0.19, 0.53);
            blade(
                m,
                q,
                d * reach * 0.34 + Y * len,
                Y * len * 0.36,
                d.cross(Y) * reach * 0.073,
                base,
                c.lerp(tip, 0.38),
                KELP,
                0.,
                0.54,
                3,
            );
        }
    }
}

fn anchor(m: &mut Mesh, a: &Patch, fine: bool) {
    let start = m.vtx.len();
    grow(m, a, fine);
    if matches!(a.form, Form::Palm | Form::Heath | Form::Meadow) {
        return;
    }
    // Follow the tangent of the actual rock at the foot and grow upright
    // toward the light. Apply the same shear to both detail levels. Its
    // maximum travel stays inside the clearance allowance below the root.
    for v in &mut m.vtx[start..] {
        if a.form == Form::Kelp && v.mat == KELP {
            // The whole frond shares a holdfast. Keep depth biased above
            // zero to distinguish a tagged stipe from unanchored grasses.
            v.motion[0] = a.p.x;
            v.motion[1] = a.p.z;
            v.motion[2] = 1. - a.p.y.min(0.);
        }
        let d = Vec3::from(v.p) - a.p;
        let drop = if a.form == Form::Kelp { 0.079 } else { 0.25 };
        let (offset, taper) = foot_shear(d, a.slope, a.h);
        v.p[1] = a.p.y + (d.y + offset).max(-drop * a.h);
        let normal = Vec3::from(v.n);
        v.n = (normal - a.slope * normal.y * taper)
            .normalize_or_zero()
            .to_array();
    }
}
fn sparks(m: &mut Mesh, p: Vec3, h: f32, c: Vec3, g: &mut Rng, n: usize) {
    if h < 0.29 {
        return;
    }
    for _ in 0..n {
        let q = p + ray(g.f32() * TAU) * g.f32() * 0.20;
        let s = g.range(0.012, 0.028);
        let motion = [g.f32(), g.range(0.09, 0.19), h, g.sym() * 0.33];
        for (i, d) in [Y, Vec3::X, -Vec3::Z, -Vec3::X, -Y, Vec3::Z]
            .into_iter()
            .enumerate()
        {
            let k = m.v(q + d * s, d, c, 11., 0.98);
            m.motion(motion);
            if i == 5 {
                for (a, b) in [(1, 2), (2, 3), (3, 5), (5, 1)] {
                    m.tri(k - 5, k - 5 + a, k - 5 + b);
                    m.tri(k - 1, k - 5 + b, k - 5 + a);
                }
            }
        }
    }
}

// Guard the entire arc swept in the shader, including the phase differences
// in bob and tail bend. The radial and vertical test is analytic for new
// patches. For the exact resident meshes, enlarge samples by the half-step.
fn safe_ring(p: Vec3, r: f32, b: f32, field: &[Patch]) -> bool {
    let zoned = world::active().generator >= 5;
    if p.y + b > -1.13 || (zoned && super::super::discoveries::reserved(p, r + b)) {
        return false;
    }
    if field.iter().any(|a| a.near_orbit(p, r, b)) {
        return false;
    }
    // The farthest point on an unsampled arc lies on its outer edge.
    // Include that exact distance and reserve the encrusting rock layer
    // separately from the obstacles already present in the scene.
    let steps = if r == 0. {
        1
    } else {
        (r * TAU / 1.92).ceil().max(6.) as i32
    };
    let halo = |s: f32| (s * s + 2. * r * (r + s) * (1. - (PI / steps as f32).cos())).sqrt();
    let protection = halo(b);
    let ground = halo(b + 1.85);
    (0..steps).all(|i| {
        let q = p + ray(i as f32 * TAU / steps as f32) * r;
        (!zoned || q.y + b <= super::super::surface::trough(q.x, q.z) - 0.015)
            && terrain::sphere_clear(q, ground)
            && clearance::resident_clear(q, protection)
            && (!zoned || clearance::away_from_residents(q, protection))
    })
}

// Two horizontal circuits can pass one above the other or one inside
// the other. Their swept tubes only touch if the closest points overlap.
#[derive(Clone, Copy)]
struct Circuit {
    pivot: Vec3,
    radius: f32,
    guard: f32,
}
impl Circuit {
    fn intersects(self, other: Self) -> bool {
        let delta = self.pivot - other.pivot;
        let d = delta.x.hypot(delta.z);
        let gap = (d - self.radius - other.radius)
            .max((self.radius - other.radius).abs() - d)
            .max(0.);
        gap * gap + delta.y * delta.y <= (self.guard + other.guard).powi(2)
    }
}

mod pods;
pub(in crate::island) use pods::entrances;

// The central part of a deep basin has room for much broader turns than
// the 16 m feeding cells. Give these visitors first choice, then let the
// small fish fill the water around, above and below their courses.
fn crossings(m: &mut Mesh, i: i32, j: i32, seed: u64, field: &[Patch]) -> Vec<Circuit> {
    if world::active().generator < 5 {
        return Vec::new();
    }
    let mut passages = pods::shelf(m, i, j, seed, field);
    let mut current = Rng::new(world::key(seed, TIDE, i, j, 0xd660));
    let limit = passages.len() + 1 + current.below(4);
    // An occasional diving orca in a broad feeding ground. Its size,
    // heading and route are independent of any camera or tile load order.
    let mut orca = current.chance(0.37);
    for n in 0..38 {
        if passages.len() == limit {
            break;
        }
        let mut g = Rng::new(world::key(seed, TIDE, i, j, 0xd700 + n));
        let (id, size, speed) = if orca && n < 11 {
            (10, g.range(4.16, 5.56), g.range(1.66, 2.42))
        } else if g.chance(0.48) {
            (9, g.range(1.98, 2.77), g.range(0.69, 1.16))
        } else {
            (8, g.range(2.87, 4.27), g.range(1.28, 1.87))
        };
        let guard = 0.42 + size * if id == 9 { 1.68 } else { 1.19 };
        let radius = g.range(6.6, 13.2).max(size * 2.43);
        let margin = guard + radius + 2.4;
        let x = i as f32 * 64. + g.range(margin, 64. - margin);
        let z = j as f32 * 64. + g.range(margin, 64. - margin);
        let wet = -terrain::rock_top(x, z);
        if wet < 39. + guard {
            continue;
        }
        let depth = g.range(32., wet - guard - 3.8);
        let pivot = vec3(x, -depth, z);
        let lane = Circuit {
            pivot,
            radius,
            guard,
        };
        if passages.iter().any(|&p| lane.intersects(p))
            || clearance::reserved(pivot, guard + radius)
            || !safe_ring(pivot, radius, guard, field)
        {
            continue;
        }
        let turn = speed * if g.chance(0.5) { 1. } else { -1. } / radius;
        shoal::migrant(m, id, pivot, g.f32() * TAU, radius, turn, size);
        if id == 10 {
            orca = false;
        }
        passages.push(lane);
    }
    passages
}

// All the old independent spawning passes used to fill in each other's gaps.
// Sample a continuous feeding front instead, with a tilted thermocline so
// the feeding grounds at the surface don't repeat all the way down a trench.
fn front(seed: u64, p: Vec3) -> f32 {
    let s = world::mix(seed ^ TIDE) as u32;
    let u = p.x + 0.67 * p.z + 0.64 * p.y;
    let v = p.z - 0.67 * p.x - 1.14 * p.y;
    let broad = vnoise2(u / 83., v / 33., s);
    let knot = vnoise2(u / 19., v / 13., s ^ 0x73918);
    ramp(0.42, 0.79, broad * 0.77 + knot * 0.23)
}

// Bells collect on the quiet side of a front. Their patches drift across
// adjacent tile boundaries, with a separate bloom in deep, colder water.
fn bells(seed: u64, p: Vec3, bed: usize) -> f32 {
    let s = world::mix(seed ^ 0x684fa26b1a) as u32;
    let tide = vnoise2(
        (p.x - 0.51 * p.z + p.y) / 40.,
        (p.z + 0.51 * p.x + 0.79 * p.y) / 22.,
        s,
    );
    let shelter = match bed {
        0 | 5 => 0.71,
        2 | 4 => 0.43,
        _ => 0.26,
    };
    (0.017 + shelter * ramp(0.57, 0.89, tide)) * (1. - 0.69 * front(seed, p))
}

fn school(m: &mut Mesh, p: Vec3, id: usize, g: &mut Rng, field: &[Patch], large: &[Circuit]) {
    if world::active().generator >= 5 {
        let w = world::active();
        let seed = world::key(
            w.seed,
            TIDE,
            p.x.to_bits() as i32,
            p.z.to_bits() as i32,
            p.y.to_bits() as u64,
        );
        let base = if id >= 8 { 0.18 } else { 0.045 };
        if !Rng::new(seed).chance(base + 0.66 * front(w.seed, p)) {
            return;
        }
    }
    let size = [0.44, 0.33, 0.51, 0.72, 0.48, 0.69, 0.46, 0.31, 1.72, 1.11][id]
        * if world::active().generator >= 5 {
            g.range(0.66, 1.13)
        } else {
            g.range(0.86, 1.13)
        };
    let count = match id {
        8 | 9 => 1,
        3 => 2,
        7 => 5 + g.below(3),
        _ => 3 + g.below(3),
    };
    let space = size * 1.96 + 0.11;
    let r = g.range(2.35, 4.38).max(space * count as f32 / 5.1);
    let turn = g.range(0.38, 0.82) * (size + 0.55) / r * if g.chance(0.5) { 1. } else { -1. };
    let phase = TAU * g.f32();
    let spread = if count == 1 { 0. } else { 0.24 };
    // Include body length, side-to-side lashing, school spread and heave.
    let guard = size * if id == 9 { 1.63 } else { 1.13 } + spread * 1.28 + 0.18;
    for rise in [0., 1.9, 4.4, 7.1, 11.7] {
        let q = p + Y * rise;
        if q.y + guard > -12.69 {
            break;
        }
        let lane = Circuit {
            pivot: q,
            radius: r,
            guard,
        };
        if large.iter().any(|&path| lane.intersects(path)) || !safe_ring(q, r, guard, field) {
            continue;
        }
        for k in 0..count {
            let angle = phase + space * (k as f32 + g.sym() * 0.057) / r;
            let center = q + Y * spread * 0.71 * g.sym();
            shoal::migrant(
                m,
                id,
                center,
                angle,
                r + spread * g.sym(),
                turn,
                size * g.range(0.87, 1.08),
            );
        }
        break;
    }
}

fn passage(m: &mut Mesh, i: i32, j: i32, seed: u64, field: &[Patch]) {
    let large = crossings(m, i, j, seed, field);
    // Local groups occupy separate horizontal cells, with additional
    // swimmers at intermediate depths on the drop-offs and in deep water.
    for dz in 0..4 {
        for dx in 0..4 {
            let x = i * 4 + dx;
            let z = j * 4 + dz;
            let mut g = Rng::new(world::key(seed, TIDE, x, z, 0));
            let u = 16. * x as f32 + 8. + g.sym() * 1.66;
            let v = 16. * z as f32 + 8. + g.sym() * 1.66;
            let wet = -terrain::rock_top(u, v);
            if wet > 25. {
                let deep = wet - g.range(5., 8.);
                school(
                    m,
                    vec3(u, -deep, v),
                    [3, 5, 7, 9, 5, 7][g.below(6)],
                    &mut g,
                    field,
                    &large,
                );
                if deep > 44. && g.chance(0.66) {
                    school(
                        m,
                        vec3(u, -deep * g.range(0.44, 0.64), v),
                        [5, 7, 8, 9][g.below(4)],
                        &mut g,
                        field,
                        &large,
                    );
                }
            }
        }
    }
}

// The fish in a school turn together. Sample a cloud around a curving
// spine in polar space so they can swim shoulder to shoulder. The planar
// chord between two fish stays constant throughout the turn. Allow for
// independent bobbing when measuring separation in the vertical plane.
#[derive(Clone, Copy)]
struct Follower {
    phase: f32,
    offset: f32,
    lift: f32,
    length: f32,
}

fn formation(g: &mut Rng, radius: f32, size: f32, spread: f32, count: usize) -> Vec<Follower> {
    let mut fish = Vec::with_capacity(count);
    let slope = g.sym() * 0.72;
    let bank = TAU * g.f32();
    let yaw = g.range(2.1, 4.9);
    let length = (size * (count as f32 - 1.) * g.range(1.27, 1.63) / radius).clamp(1.1, 3.49);
    for trial in 0..count * 12 {
        if fish.len() == count {
            break;
        }
        // The first animal leads. The school broadens behind it and
        // thins to a handful of smaller stragglers at the tail.
        let t = if trial == 0 { 0. } else { g.f32() };
        let thickness = (0.29 + (PI * t).sin() * 0.71) * g.f32().sqrt();
        let arc = bank + yaw * t;
        let turn = g.f32() * TAU;
        let radial = 0.46 * arc.cos() + thickness * turn.cos();
        let vertical = slope * (t - 0.5) + 0.41 * arc.sin() + thickness * turn.sin();
        let scale = spread / radial.hypot(vertical).max(1.);
        let f = Follower {
            phase: t * length,
            offset: scale * radial,
            lift: scale * vertical,
            length: size * (g.range(0.83, 1.) - 0.15 * t),
        };
        if fish.iter().any(|other: &Follower| {
            let chord2 = (f.offset - other.offset).powi(2)
                + 2. * (radius + f.offset)
                    * (radius + other.offset)
                    * (1. - (f.phase - other.phase).cos());
            let vertical = ((f.lift - other.lift).abs() - 0.36).max(0.);
            chord2 + vertical * vertical < (0.79 * (f.length + other.length) + 0.05).powi(2)
        }) {
            continue;
        }
        fish.push(f);
    }
    fish
}

#[test]
fn current_school_keeps_its_envelope_through_a_turn() {
    for seed in 0..48 {
        for (radius, length, spread) in [(2.4, 0.55, 0.28), (4.1, 1.18, 1.21), (3.8, 0.75, 0.83)] {
            let members = formation(&mut Rng::new(seed), radius, length, spread, 9);
            assert!(!members.is_empty());
            for (i, f) in members.iter().enumerate() {
                assert!(f.offset.hypot(f.lift) <= spread + 0.00001);
                assert!(f.length > 0. && f.length <= length);
                for step in 0..24 {
                    let t = step as f32 * 0.87;
                    let pos = |a: &Follower| {
                        let lift = (a.length * 79. + t * 0.71).sin() * 0.18;
                        ray(t * 0.31 - a.phase) * (radius + a.offset) + Y * (a.lift + lift)
                    };
                    for g in &members[..i] {
                        assert!(pos(f).distance(pos(g)) > 0.79 * (f.length + g.length));
                    }
                }
            }
        }
    }
}

// Schools follow streaks of plankton across the drop-offs. A band of
// untouched water separates neighbours in depth, and each turning circle
// fits its own 16 m cell. Deep shelf visitors are already in 'routes'.
fn pelagic(m: &mut Mesh, i: i32, j: i32, seed: u64, field: &[Patch]) {
    if world::active().generator < 5 {
        return;
    }
    let routes = clearance::orbits(m);
    for dz in 0..4 {
        for dx in 0..4 {
            let x = i * 4 + dx;
            let z = j * 4 + dz;
            // Include the open water above the deepest trenches. Large
            // solitary rays use a wider vertical buffer than the small fish.
            for lane in 0..14 {
                let mut g = Rng::new(world::key(seed, TIDE, x, z, 0x2400 + lane));
                let u = x as f32 * 16. + 8. + g.sym() * 1.52;
                let v = z as f32 * 16. + 8. + g.sym() * 1.52;
                let y = 18.7 + lane as f32 * 9.5 + g.sym() * 1.28;
                if terrain::rock_top(u, v) > -y - 3. {
                    if lane > 3 {
                        break;
                    }
                    continue;
                }
                let food = vnoise2(
                    (u + 0.78 * v) / 34.,
                    (v - 0.35 * u) / 15.,
                    seed as u32 ^ (lane as u32 + 0x61a),
                );
                let bounty = ramp(0.18, 0.68, food);
                if !g.chance(if lane < 4 {
                    0.43 + 0.57 * bounty
                } else {
                    0.22 + 0.63 * bounty
                }) {
                    continue;
                }
                let bed = habitat::column(u, v).dominant();
                let center = vec3(u, -y, v);
                let grounds = front(seed, center);
                if !g.chance(0.037 + (0.25 + 0.52 * bounty) * grounds) {
                    continue;
                }
                // One large animal patrols some of the gaps between schools.
                // Its complete swept orbit remains inside this cell, including
                // both wing tips at the widest part of the ray's stroke.
                if g.chance(if lane > 3 { 0.39 } else { 0.22 }) {
                    let ray = g.chance(if bed == 5 { 0.76 } else { 0.46 });
                    let scale = if ray {
                        g.range(1.32, 1.82)
                    } else {
                        g.range(1.92, 2.60)
                    };
                    let guard = scale * if ray { 1.63 } else { 1.15 } + 0.36;
                    let radius = (6.40 - guard).min(4.28);
                    if !routes
                        .iter()
                        .any(|path| path.overlaps(center, radius + guard))
                        && safe_ring(center, radius, guard, field)
                    {
                        let turn =
                            g.range(0.58, 0.98) * if g.chance(0.5) { 1. } else { -1. } / radius;
                        shoal::migrant(
                            m,
                            if ray { 9 } else { 8 },
                            center,
                            g.f32() * TAU,
                            radius,
                            turn,
                            scale,
                        );
                        continue;
                    }
                }
                let id = match bed {
                    _ if lane > 3 => [2, 3, 5, 7, 5, 7, 4][g.below(7)],
                    4 => [0, 1, 2, 3, 6, 7, 0, 7, 5][g.below(9)],
                    3 => [2, 5, 6, 4, 1][g.below(5)],
                    _ => [1, 4, 5, 7, 0, 6, 3][g.below(7)],
                };
                let size = [0.74, 0.69, 0.97, 1.06, 0.92, 1.08, 0.88, 0.60][id]
                    * g.range(0.86, 1.22)
                    * (1. + 0.16 * ramp(33., 69., y));
                let guard = 1.12 * size + 1.08;
                let radius = g.range(3.34, 4.55).min(6.41 - guard);
                if routes
                    .iter()
                    .any(|path| path.overlaps(center, radius + guard))
                    || !safe_ring(center, radius, guard, field)
                {
                    continue;
                }
                let spacing = size * g.range(1.91, 2.26) + 0.09;
                let count =
                    (4 + (food * 7.) as usize + g.below(3)).min((radius * 4.48 / spacing) as usize);
                let turn =
                    g.range(0.54, 0.85) * (size + 0.39) * if g.chance(0.5) { 1. } else { -1. }
                        / radius;
                let phase = g.f32() * TAU;
                // Stay within the existing 1.08 m clearance allowance.
                for f in formation(&mut g, radius, size, 0.83, count) {
                    shoal::migrant(
                        m,
                        id,
                        center + f.lift * Y,
                        phase - turn.signum() * f.phase,
                        radius + f.offset,
                        turn,
                        f.length,
                    );
                }
            }
        }
    }
}

// Grazers cross the open ceiling between canopy tips. Sample after the
// main forest and nursery are complete, so an extra school never deletes
// a mature patch or a previously viable route through the kelp.
fn grazers(m: &mut Mesh, i: i32, j: i32, seed: u64, field: &[Patch]) {
    let paths = clearance::orbits(m);
    let mut schools: Vec<(Vec3, f32)> = Vec::new();
    for k in 0..34 {
        let mut g = Rng::new(world::key(seed, TIDE, i, j, 0x6310 + k));
        let x = i as f32 * 64. + g.range(4.1, 59.9);
        let z = j as f32 * 64. + g.range(4.1, 59.9);
        let wet = -terrain::rock_top(x, z);
        if wet < 4.95 {
            continue;
        }
        let bed = habitat::column(x, z).dominant();
        let id = match bed {
            2 => [0, 2, 6, 7, 6, 4, 7, 5][g.below(8)],
            3 | 5 => [0, 4, 6, 7, 5, 1][g.below(6)],
            _ => [0, 1, 4, 4, 6, 2, 6, 1, 0][g.below(9)],
        };
        let size = [0.83, 0.68, 0.78, 0.83, 0.86, 0.94, 0.76, 0.51][id] * g.range(0.86, 1.20);
        let guard = 0.98 * size + 0.64;
        let radius = g.range(1.58, 2.63).min(4.06 - guard);
        let depth = g.range(2.39, 3.86).min(wet * 0.39).max(1.16 + guard);
        let center = vec3(x, -depth, z);
        // Forest openings and shallow lagoons are worth grazing. In a
        // trench these fish should be on the reef, not below the surface.
        let shelf = ramp(38., 7., wet).max(if bed == 2 { 0.72 } else { 0. });
        if !g.chance(shelf * (0.06 + 0.63 * front(seed, center))) {
            continue;
        }
        if schools
            .iter()
            .any(|&(p, r)| p.distance_squared(center) < (r + guard + radius).powi(2))
            || !safe_ring(center, radius, guard, field)
        {
            continue;
        }
        // Test the capsule covering each arc against all animal sweeps,
        // allowing independent groups at different elevations.
        let halo =
            (guard * guard + 2. * radius * (radius + guard) * (1. - (PI / 12.).cos())).sqrt();
        if (0..12).any(|s| {
            let p = center + ray(TAU * s as f32 / 12.) * radius;
            paths.iter().any(|path| path.overlaps(p, halo))
        }) {
            continue;
        }
        schools.push((center, radius + guard));
        let spacing = size * g.range(1.76, 2.02);
        let count = (3 + g.below(5))
            .min((radius * 4.3 / spacing) as usize)
            .max(2);
        let phase = g.f32() * TAU;
        let turn = g.range(0.42, 0.71) * if g.chance(0.5) { 1. } else { -1. } / radius;
        let crest = g.f32() * TAU;
        for n in 0..count {
            let t = n as f32 / (count - 1) as f32;
            let a = phase - turn.signum() * (n as f32 + g.sym() * 0.061) * spacing / radius;
            let lift = (crest + 3.72 * t).sin() * 0.22 + g.sym() * 0.13;
            let side = (crest + 4.25 * t).cos() * 0.14 + g.sym() * 0.084;
            shoal::migrant(
                m,
                id,
                center + Y * lift,
                a,
                radius + side,
                turn,
                size * g.range(0.85, 1.05),
            );
        }
    }
}

// Fill unoccupied water between the reef and the deeper migrating fish.
// Run after spawning the local wildlife so these visitors yield to every
// established swimming path, including the vertical reach of jellyfish.
#[test]
fn shoals_have_room_for_a_full_run() {
    for seed in [405u64, 693417, 2036] {
        for (radius, size, spread) in [(2.75, 0.221, 0.78), (4.25, 0.275, 1.22)] {
            let mut g = Rng::new(seed);
            let f = formation(&mut g, radius, size, spread, 70);
            assert!(f.len() >= 54, "only {} fit at {radius}", f.len());
            assert!(f.iter().all(|s| s.lift.hypot(s.offset) < spread + 0.001));
        }
    }
}

fn current_shoals(m: &mut Mesh, i: i32, j: i32, seed: u64, field: &[Patch]) {
    let routes = clearance::orbits(m);
    let mut occupied: Vec<(Vec3, f32)> = Vec::new();
    let origin = vec3(i as f32 * 64., 0., j as f32 * 64.);
    // The final band follows the seabed. It fills pockets down the
    // slopes between the horizontal currents, which may pass well above
    // a reef or far below the neighbouring shelf.
    // A passing shoal occupies a real, clearance-tested current. Some
    // tiles never see a run. The narrows above the shelf get a chance
    // independently from the deep plankton bands.
    let mut migration = Rng::new(world::key(seed, TIDE, i, j, 0xd16e));
    let mut run = migration.chance(0.67);
    let near_surface = migration.chance(0.42);
    for band in 0..=14 {
        let surface = band == 0;
        let reef = band == 14;
        let (tries, capacity) = match band {
            0 => (83, 7),
            1..=5 => (43, 6),
            14 => (58, 5),
            _ => (21, 4),
        };
        let mut groups = 0;
        for sample in 0..tries {
            if groups == capacity {
                break;
            }
            // Short runs of juveniles fit the narrow clearances immediately
            // below the wave trough, above the taller forest and fern tips.
            let juvenile = surface && sample >= 34;
            let key = if juvenile {
                0xa800 + sample
            } else {
                0xa000 + band * 128 + sample
            };
            let mut g = Rng::new(world::key(seed, TIDE, i, j, key));
            let pocket = !surface && (sample >= 21 || reef && sample % 2 == 0);
            let margin = if juvenile {
                3.17
            } else if surface {
                4.2
            } else if pocket {
                4.72
            } else {
                7.3
            };
            let x = origin.x + g.range(margin, 64. - margin);
            let z = origin.z + g.range(margin, 64. - margin);
            let floor = terrain::rock_top(x, z);
            let d = if reef {
                if floor > -41. {
                    continue;
                }
                -floor
                    - if pocket {
                        g.range(4.2, 7.7)
                    } else {
                        g.range(7., 11.5)
                    }
            } else if juvenile {
                g.range(1.85, 2.11)
            } else if surface {
                g.range(1.94, 2.57)
            } else {
                14.6 + (band - 1) as f32 * 8.8 + g.sym() * 3.79
            };
            if floor
                > -d - if surface {
                    2.7
                } else if reef {
                    4.1
                } else {
                    4.9
                }
            {
                continue;
            }
            // A long plume of food crosses many cells. Break it up with a
            // finer signal to create dense knots and broad gaps between them.
            let streak = vnoise2(
                (x + 0.61 * z) / 72. + d * 0.018,
                (z - 0.61 * x) / 19. - d * 0.063,
                seed as u32 ^ 0x29bc,
            );
            let knot = vnoise2(x / 17., z / 14., seed as u32 ^ (band as u32 + 0xf391));
            // Bait gathers in the moving water above the lip. Leave much
            // of the protected sand to solitary fish and visiting rays.
            let shelf = crate::island::pacific::sample(seed, vec3(x, -d, z));
            let plankton =
                shelf.drop.max(shelf.tower * 0.76) * ramp(56., 28., d) * ramp(0.22, 0.6, knot);
            let food = ramp(0.19, 0.78, streak * 0.63 + knot * 0.37 + 0.34 * plankton);
            let grounds = front(seed, vec3(x, -d, z)).max(plankton);
            let chance = (0.025 + grounds * (0.25 + 0.41 * food)) * (1. - 0.79 * shelf.sand);
            if !g.chance(chance) {
                continue;
            }
            let bed = habitat::column(x, z).dominant();
            let pulse = run
                && !juvenile
                && !pocket
                && (!surface || near_surface)
                && (food > 0.15 || band > 3)
                && migration.chance(0.56 + 0.33 * food);
            let bait =
                pulse || (!juvenile && !pocket && !surface && plankton > 0.24 && g.chance(0.82));
            let kind = if pulse {
                7
            } else if bait {
                if g.chance(0.75) {
                    7
                } else {
                    5
                }
            } else if juvenile {
                match bed {
                    1 | 6 => [0, 1, 4, 6, 6][g.below(5)],
                    _ => [2, 4, 6, 7, 7][g.below(5)],
                }
            } else if surface {
                match bed {
                    1 | 6 => [0, 4, 6, 6, 7, 7][g.below(6)],
                    _ => [2, 6, 7, 7, 4][g.below(5)],
                }
            } else if reef {
                // Lanternfish trace a shoulder in compact schools. A
                // grouper or a few broad bream favour the sheltered side.
                [7, 7, 7, 2, 3, 5][g.below(6)]
            } else if band > 5 {
                [2, 5, 7, 7][g.below(4)]
            } else {
                match bed {
                    2 => [2, 4, 5, 6, 6, 7][g.below(6)],
                    3 => [0, 2, 3, 5, 6, 6][g.below(6)],
                    4 => [0, 2, 4, 4, 5, 6, 7][g.below(7)],
                    _ => [0, 2, 4, 5, 6, 7][g.below(6)],
                }
            };
            let (size, spread, radius) = if pulse {
                if surface {
                    (g.range(0.195, 0.245), 0.78, 2.75)
                } else {
                    (
                        g.range(0.231, 0.315),
                        g.range(0.92, 1.37),
                        g.range(3.25, 4.65),
                    )
                }
            } else if bait {
                (
                    g.range(0.44, 0.62),
                    g.range(1.17, 1.58),
                    g.range(3.95, 4.97),
                )
            } else if juvenile {
                (g.range(0.39, 0.53), 0.12, g.range(1.53, 2.17))
            } else if surface {
                (g.range(0.42, 0.61), 0.28, g.range(1.94, 2.88))
            } else if pocket {
                (g.range(0.71, 1.06), 0.53, g.range(1.94, 2.78))
            } else {
                let length = [1.12, 0.81, 1.32, 1.62, 1.19, 1.47, 1.07, 0.78][kind];
                (
                    length * g.range(0.81, 1.23),
                    g.range(0.89, 1.39),
                    g.range(3.19, 4.72),
                )
            };
            let guard = size * 1.15 + spread + 0.23;
            let radius = radius.min(margin - guard - 0.22);
            let center = vec3(x, -d.max(1.16 + guard), z);
            let reach = radius + guard;
            if occupied
                .iter()
                .any(|&(p, r)| p.distance_squared(center) < (reach + r).powi(2))
                || clearance::reserved(center, reach)
            {
                continue;
            }
            // The halo covers the entire gap between successive probes.
            // A path can pass through another school's empty centre.
            let halo =
                (guard * guard + 2. * radius * (radius + guard) * (1. - (PI / 16.).cos())).sqrt();
            if (0..16).any(|n| {
                let p = center + ray(TAU * n as f32 / 16.) * radius;
                routes.iter().any(|path| path.overlaps(p, halo))
            }) || !safe_ring(center, radius, guard, field)
            {
                continue;
            }
            let count = if pulse {
                30 + migration.below(41)
            } else if bait {
                19 + g.below(15)
            } else if reef && kind == 3 {
                1 + g.below(3)
            } else {
                2 + g.below(4) + (food * grounds * 7.) as usize
            };
            let turn =
                g.range(0.57, 0.89) * (size + 0.36) * if g.chance(0.5) { 1. } else { -1. } / radius;
            let phase = g.f32() * TAU;
            let followers = formation(&mut g, radius, size, spread, count);
            if pulse {
                if followers.len() < 30 {
                    continue;
                }
                run = false;
                if std::env::var_os("MOONVEIL_RUN_LOG").is_some() {
                    eprintln!(
                        "Bait site {} {:?} reef {} radius {:.2}",
                        followers.len(),
                        center,
                        bed,
                        radius
                    );
                }
            }
            if bait && std::env::var_os("MOONVEIL_PACIFIC_LOG").is_some() {
                eprintln!(
                    "Pacific baitfish x{} {:?} radius {:.2}",
                    followers.len(),
                    center,
                    radius
                );
            }
            for f in followers {
                shoal::migrant(
                    m,
                    kind,
                    center + f.lift * Y,
                    phase - turn.signum() * f.phase,
                    radius + f.offset,
                    turn,
                    f.length,
                );
            }
            occupied.push((center, reach));
            groups += 1;
        }
    }
    // Drifting knots of bells in the narrow spaces between the feeding
    // groups. Vary the depth continuously, rather than tracing the bands.
    for sample in 0..65 {
        let mut g = Rng::new(world::key(seed, TIDE, i, j, 0xac00 + sample));
        let x = origin.x + g.range(5.4, 58.6);
        let z = origin.z + g.range(5.4, 58.6);
        let y = -g.range(13.4, 56.);
        if terrain::rock_top(x, z) > y - 6. {
            continue;
        }
        let bed = habitat::column(x, z).dominant();
        if !g.chance(bells(seed, vec3(x, y, z), bed)) {
            continue;
        }
        let (ink, pearl) = match bed {
            3 => (rgb(0xd32e18), rgb(0xffce52)),
            2 => (rgb(0x216e73), rgb(0xbdffbf)),
            4 => (rgb(0x3558d4), rgb(0xa6fcff)),
            5 => (rgb(0x6038bb), rgb(0xf8bdff)),
            _ => (rgb(0x7e3592), rgb(0xf89edb)),
        };
        let turn = ray(g.f32() * TAU);
        // Keep one larger bell among occasional smaller companions,
        // leaving more of the schools visible between the filaments.
        let size = g.range(0.53, 1.15) * (1. - 0.33 * ramp(23., 42., -y));
        for member in 0..=g.below(3) {
            let t = member as f32;
            let r = size / (1. + t * 0.75);
            let p = vec3(x, y, z) + t * (1.88 * turn + 1.56 * Y);
            let mid = p - Y * (1.11 * r);
            let guard = r * 2.76 + 0.32;
            if occupied
                .iter()
                .any(|&(q, reach)| mid.distance_squared(q) < (guard + reach).powi(2))
                || routes.iter().any(|path| path.overlaps(mid, guard))
                || clearance::reserved(mid, guard)
                || !safe_ring(mid, 0., guard, field)
            {
                continue;
            }
            occupied.push((mid, guard));
            medusa(m, p, r, ink, pearl, &mut g);
        }
    }
}

// A scalloped bell turns back onto itself at the rim. The long trailing
// filaments and short central oral arms share the bell's vertical pulse.
// Per-vertex arc length controls the secondary wave in shore.wgsl.
fn medusa(m: &mut Mesh, p: Vec3, r: f32, ink: Vec3, pearl: Vec3, g: &mut Rng) {
    use crate::island::tidepool::skin_payload;
    let first_vertex = m.vtx.len();
    let phase = g.f32() * TAU;
    let speed = g.range(0.53, 0.91);
    let motion = [phase, speed, g.range(0.17, 0.31), r * g.range(0.46, 0.78)];
    let large = r > 0.35;
    let n = if large { 56 } else { 24 };
    for j in 0..8 {
        let radius = [0., 0.38, 0.72, 0.91, 1., 0.94, 0.76, 0.][j];
        let lift = [0.81, 0.76, 0.59, 0.29, 0.06, -0.01, 0.11, 0.33][j];
        for q in 0..=n {
            let a = q as f32 * TAU / n as f32;
            let d = ray(a);
            let rib = (a * 8.).cos();
            let w = radius * (1. + 0.036 * rib);
            let h = lift - 0.076 * radius * radius * radius * rib;
            let tone = [0.80, 0.52, 0.18, 0.09, 0.82, 0.97, 0.24, 0.69][j];
            let spokes = if large {
                0.17 * (a * 16. + phase + radius).cos() + 0.13 * (a * 24.).sin()
            } else {
                0.
            };
            let c = ink.lerp(pearl, (tone + 0.17 * rib + spokes * radius).clamp(0., 1.));
            let normal = (d * w + Y * (0.82 - j as f32 * 0.18)).normalize();
            let rest = d * w + Y * h;
            let k = m.v(p + r * rest, normal, skin_payload(c, rest), 12., 0.);
            m.motion(motion);
            if j > 0 && q > 0 {
                stitch(m, k, n + 1)
            }
        }
    }
    let strands = if large { 14 } else { 10 };
    for j in 0..strands {
        let arm = j >= strands - 4;
        let a = phase + j as f32 * GOLD;
        let d = ray(a);
        let side = d.cross(Y);
        let len = if arm {
            g.range(1.12, 1.94)
        } else {
            g.range(2.33, 3.17)
        };
        let offset = if arm { 0.31 } else { 0.81 };
        let width = if arm { 0.136 } else { 0.037 };
        let rows = if large { 16 } else { 9 };
        for k in 0..=rows {
            let t = k as f32 / rows as f32;
            let u = t * 8. + a;
            let x = d * (offset * (1. - 0.31 * t) + 0.13 * t * u.cos()) + side * 0.12 * t * u.sin();
            let foot = p + r * (x + Y * (0.124 - len * t));
            let across = ray(a + t * 4.2);
            let w = width * (1. - t * 0.82) * (0.96 + 0.19 * (u * 2.3).cos());
            let c = ink.lerp(
                pearl,
                if arm {
                    0.59 + 0.26 * u.sin()
                } else {
                    0.16 + 0.55 * t
                },
            );
            // Keep each oral arm's longitudinal pigment bands fixed as it bends.
            let rest = vec3(-1., t, if arm { 5. } else { 3. });
            let first = m.v(
                foot - across * r * w,
                d,
                skin_payload(c * 0.89, rest),
                12.,
                t,
            );
            m.motion(motion);
            m.v(
                foot + across * r * w,
                d,
                skin_payload(c, rest.with_x(1.)),
                12.,
                t,
            );
            m.motion(motion);
            if k > 0 {
                m.quad(first - 2, first - 1, first + 1, first)
            }
        }
    }
    crate::island::salvage::anchored(m, p, r, "Jellyfish", first_vertex);
}
fn drifters(m: &mut Mesh, i: i32, j: i32, seed: u64, field: &[Patch]) {
    let routes = clearance::orbits(m);
    let mut occupied = Vec::new();
    for k in 0..13 {
        let mut g = Rng::new(world::key(seed, TIDE, i, j, k + 13));
        let x = i as f32 * 64. + g.range(6., 58.);
        let z = j as f32 * 64. + g.range(6., 58.);
        let depth = -terrain::rock_top(x, z);
        if depth < 6.7 {
            continue;
        }
        let bed = habitat::column(x, z).dominant();
        let dark = bed == 0 || bed == 5;
        if !g.chance(if dark { 0.95 } else { 0.53 }) {
            continue;
        }
        let (ink, pearl) = match bed {
            0 => (rgb(0x6842be), rgb(0x9bfffa)),
            3 => (rgb(0xb33037), rgb(0xffcb65)),
            5 => (rgb(0x2651b0), rgb(0x75ecf7)),
            _ => (rgb(0x9e5286), rgb(0xffd9b0)),
        };
        let depth = if depth > 25. && g.chance(0.46) {
            g.range(12., depth - 6.)
        } else {
            g.range(3.6, (depth - 3.).min(12.))
        };
        if world::active().generator >= 5 && !g.chance(1.8 * bells(seed, vec3(x, -depth, z), bed)) {
            continue;
        }
        let count = 1 + g.below(if dark { 4 } else { 3 });
        for n in 0..count {
            let p =
                vec3(x, -depth, z) + ray(GOLD * n as f32) * n as f32 * 0.82 + Y * g.sym() * 0.65;
            let r = g.range(0.14, 0.34);
            // The moving filaments remain inside a sphere centred below
            // the bell for every phase and sea state.
            let mid = p - Y * 1.11 * r;
            let guard = 2.76 * r + 0.32;
            if safe_ring(mid, 0., guard, field)
                && !clearance::reserved(mid, guard)
                && !routes.iter().any(|path| path.overlaps(mid, guard))
            {
                occupied.push((mid, guard));
                medusa(m, p, r, ink, pearl, &mut g)
            }
        }
    }
    if world::active().generator < 5 {
        return;
    }
    // The deeper cohort has an independent address space. Follow the local
    // seafloor so it stays visible in the depths, including below 100 m.
    for k in 0..148 {
        let mut g = Rng::new(world::key(seed, TIDE, i, j, 0x1600 + k));
        let x = i as f32 * 64. + g.range(3.3, 60.7);
        let z = j as f32 * 64. + g.range(3.3, 60.7);
        let mut floor = terrain::rock_top(x, z);
        if k >= 62 {
            // A second bloom follows the thermocline over deep drop-offs.
            let band = if k < 101 {
                [25., 44.][g.below(2)] + g.sym() * 2.3
            } else {
                g.range(52., 126.)
            };
            if floor >= -band {
                continue;
            }
            floor = -band;
        } else if floor > -35. {
            continue;
        }
        let bed = habitat::column(x, z).dominant();
        let (ink, pearl) = match bed {
            3 => (rgb(0xed4c13), rgb(0xffda63)),
            5 => (
                rgb(0x4c38c7),
                if g.chance(0.63) {
                    rgb(0x93deff)
                } else {
                    rgb(0xe4abff)
                },
            ),
            0 => (rgb(0x8039b5), rgb(0xfa94ff)),
            4 => (rgb(0x18739f), rgb(0x99f9ff)),
            2 => (rgb(0x92642d), rgb(0xffeb8a)),
            _ if g.chance(0.36) => (rgb(0x1e7c96), rgb(0x9ffdd0)),
            _ => continue,
        };
        let r = if floor < -34. && g.chance(0.17) {
            g.range(0.60, 0.87)
        } else {
            g.range(0.37, 0.74) * (1. - 0.23 * ramp(28., 54., -floor))
        };
        let guard = 2.76 * r + 0.32;
        let lift = g.range(3.3, 8.9);
        if !g.chance(bells(seed, vec3(x, floor + lift, z), bed)) {
            continue;
        }
        for rise in [lift, 9.] {
            let p = vec3(x, floor + rise, z);
            let mid = p - Y * 1.11 * r;
            if occupied
                .iter()
                .any(|&(other, radius)| mid.distance_squared(other) < (guard + radius).powi(2))
                || routes.iter().any(|path| path.overlaps(mid, guard))
                || clearance::reserved(mid, guard)
                || !safe_ring(mid, 0., guard, field)
            {
                continue;
            }
            occupied.push((mid, guard));
            medusa(m, p, r, ink, pearl, &mut g);
            break;
        }
    }
    current_shoals(m, i, j, seed, field);
}

// Filament and blade colonies cling to exposed shoulders below a fan.
// Keep them within its existing reserved volume and fit each root to the
// local triangle independently, rejecting cracks and sharp changes of face.
pub(super) fn skirt(
    m: &mut Mesh,
    p: Vec3,
    normal: Vec3,
    span: f32,
    phase: f32,
    pigment: Vec3,
    tip: Vec3,
) {
    if normal.y < 0.48 || span < 0.69 {
        return;
    }
    let seed = world::active().seed;
    let mut g = Rng::new(world::key(
        seed,
        GROWTH,
        (p.x * 43.).round() as i32,
        (p.z * 43.).round() as i32,
        0x4772,
    ));
    let heading = phase + g.sym() * 0.47;
    let side = ray(heading);
    let across = side.cross(Y);
    let radius = span.min(2.74);
    let count = 5 + g.below(9);
    let shade = rgb(0x225343).lerp(pigment, 0.46);
    let glaze = pigment.lerp(tip, 0.32);
    for k in 0..count {
        let t = (k as f32 + 0.5 + g.sym() * 0.4) / count as f32 * 2. - 1.;
        let slide = (t * 5.1 + phase).sin() * 0.14 + g.sym() * 0.18;
        let at = p + radius * (side * (0.57 * t) + across * slide);
        let (q, n) = terrain::bed_contact(at.x, at.z);
        if n.dot(normal) < 0.73 || (q - p).length() > radius * 0.58 || q.y > -0.83 {
            continue;
        }
        let up = (n + Y * 0.46).normalize();
        let axis = (side - up * up.dot(side)).normalize_or_zero();
        let base = q - n * (0.032 + 0.041 * radius);
        let h = (radius * g.range(0.11, 0.29)).min(0.64);
        let tint = shade.lerp(glaze, g.range(0.39, 1.));
        let start = m.vtx.len();
        for j in 0..4 + g.below(4) {
            let a = heading + GOLD * j as f32 + g.sym() * 0.24;
            let d = axis * a.cos() + up.cross(axis) * a.sin();
            let rise = h * g.range(0.53, 1.07);
            let width = g.range(0.041, 0.12);
            blade(
                m,
                base,
                up * rise + d * h * 0.53 + axis * h * 0.22,
                (up - d) * h * 0.68,
                d.cross(up) * h * width,
                shade * 0.69,
                tint,
                KELP,
                0.,
                0.64,
                5,
            );
        }
        for v in &mut m.vtx[start..] {
            v.motion = [q.x, q.z, 1., h];
        }
    }
}

// A broken ribbon of undergrowth fills the light between mature colonies.
// Each runner has its own address, so losing one root at a cliff or a swim
// lane never shifts its neighbours. Grow all runners on the triangle mesh.
fn runners(m: &mut Mesh, seed: u64, i: i32, j: i32) {
    let schools = clearance::orbits(m);
    let border = border_routes(i, j);
    let key = 0x7368_656c_6672_756e;
    for iz in 0..12 {
        for ix in 0..12 {
            let u = 12 * i + ix;
            let v = 12 * j + iz;
            let mut g = Rng::new(world::key(seed, key, u, v, 0));
            let x = (u as f32 + g.f32()) * 64. / 12.;
            let z = (v as f32 + g.f32()) * 64. / 12.;
            let (p, normal) = terrain::bed_contact(x, z);
            if p.y > -0.96 || normal.y < 0.49 {
                continue;
            }
            let habitat = habitat::column(x, z);
            let f = ecology::grove(seed, p, normal, &habitat);
            // Adjacent colonies share pigments and face the same surge, while
            // braided channels stay open through the foreground.
            let fleck = vnoise2(
                x * 0.11 - z * 0.06,
                z * 0.17 + x * 0.14,
                seed as u32 ^ 0x4761,
            );
            let vigor = ramp(0.15, 0.74, fleck * 0.73 + (1. - f.canopy) * 0.27);
            if !g.chance((0.34 + 0.64 * vigor) * (1. - 0.77 * f.stand.sun)) {
                continue;
            }
            let bed = habitat.dominant();
            if bed == 1 && p.y > -22. && !g.chance(0.09 + 0.86 * f.cover) {
                continue;
            }
            let (pigment, tip, glow) = colonies::hues(bed, &mut g);
            let color = match bed {
                0 => pigment.lerp(rgb(0x6842bd), 0.57),
                2 => pigment
                    .lerp(rgb(0x527335), 0.78)
                    .lerp(rgb(0xaa3b34), f.stand.roots * 0.78)
                    .lerp(rgb(0xeacc71), f.stand.sun * 0.81),
                3 => pigment.lerp(rgb(0xbe5424), 0.55),
                5 => pigment.lerp(rgb(0x353997), 0.47),
                _ => pigment,
            };
            let phase = f.flow + g.sym() * 0.65;
            let along = ray(phase);
            let lateral = along.cross(Y);
            let span = g.range(0.79, 2.83);
            let branch = g.range(0.21, 0.85);
            let count = 4 + (vigor * 6.) as usize + g.below(6);
            let size = g.range(0.57, 1.24) * (0.72 + 0.56 * vigor);
            let family = (g.f32() * 0.39 + f.family * 0.61).clamp(0., 1.);
            for k in 0..count {
                let mut child = Rng::new(world::key(seed, key, u, v, k as u64 + 1));
                let t = (k as f32 + child.f32()) / count as f32 * 2. - 1.;
                let drift = branch * (0.61 * (t * 4.2 + phase).sin() + child.sym() * 0.77);
                let at = p + along * span * t + lateral * drift;
                if at.x.abs().max(at.z.abs()) > 1022. {
                    continue;
                }
                let (q, n) = terrain::bed_contact(at.x, at.z);
                if n.y < 0.50 || q.y > -0.91 || (q.y - p.y).abs() > 2.34 {
                    continue;
                }
                let h = (size * (1. - 0.62 * t.abs()) * child.range(0.36, 1.17))
                    .min((-q.y - 0.57) * 0.77)
                    .min(0.94);
                if h < 0.13 {
                    continue;
                }
                let up = (n + Y * 0.35).normalize();
                let center = q + up * (h * 0.39);
                let radius = h * 1.12 + 0.19;
                if clearance::reserved(center, radius)
                    || border(center, radius)
                    || super::super::discoveries::bed_reserved(center, radius)
                    || schools.iter().any(|s| s.overlaps(center, radius))
                {
                    continue;
                }
                let tangent = (along - up * along.dot(up)).normalize_or_zero();
                let across = up.cross(tangent);
                let foot = q - n * (0.046 + 0.095 * h);
                let young = color.lerp(tip, child.range(0.11, 0.40));
                let stone = rgb(0x345345).lerp(color, 0.34);
                let start = m.vtx.len();
                let shape = family + child.sym() * 0.19;
                let upright = shape > 0.52 && bed != 2;
                let blades = 5 + child.below(6);
                for a in 0..blades {
                    let angle = GOLD * a as f32 + phase + child.sym() * 0.31;
                    let dir = angle.cos() * tangent + angle.sin() * across;
                    let len = h * child.range(0.57, 1.07);
                    let bend = tangent * len * child.range(0.14, 0.39);
                    let tip_color = young.lerp(tip, child.range(0.05, 0.47));
                    let axis = dir * h * child.range(0.18, 0.50);
                    if upright && a % 2 == 0 {
                        // Small, irregular branches form a short fan. The
                        // fork starts on a shared root below the substrate.
                        let base = foot + up * len * 0.47 + axis * 0.41;
                        let end = foot + up * len * 0.9 + axis + bend * 0.34;
                        let tint = tip_color.lerp(tip, (glow * f.glow * 0.55).min(0.61));
                        // These short, flexible stems yield exactly like grass.
                        // A single tapered strip keeps the moving tip attached.
                        pipe(m, 5, KELP, 3, |s| {
                            let axis = foot.lerp(base, s).lerp(base.lerp(end, s), s);
                            (axis, h * (0.044 - 0.023 * s), stone.lerp(tint, s), 0.39 * s)
                        });
                    } else {
                        let lift = if upright { 0.51 } else { 0.86 };
                        let w = h * child.range(0.032, 0.081);
                        let reach = up * len * lift + axis + bend;
                        let arch = (up - dir) * len * 0.59 + across * len * (a as f32).cos() * 0.23;
                        let width = dir.cross(up) * w;
                        // Young forest recruits unfurl one or two broader
                        // blades among their darker, narrower first leaves.
                        // Use the existing axes and the same reserved volume.
                        let tint = if bed == 2 {
                            tip_color.lerp(rgb(0x377347), 0.61 - 0.30 * shape)
                        } else {
                            tip_color
                        };
                        if bed == 2 && a % 5 == 0 && h > 0.21 {
                            ribbon(
                                m,
                                foot,
                                reach,
                                arch,
                                width * 1.17,
                                angle,
                                stone * 0.63,
                                tint.lerp(rgb(0xc38a31), 0.28),
                                0.,
                                0.36,
                                8,
                            );
                        } else {
                            blade(
                                m,
                                foot,
                                reach,
                                arch,
                                width,
                                stone * 0.79,
                                tint,
                                KELP,
                                0.,
                                0.36,
                                5,
                            );
                        }
                    }
                }
                for v in &mut m.vtx[start..] {
                    v.motion = [q.x, q.z, 1., h];
                    v.aux = (v.aux * 1.80).min(0.85);
                }
                m.soft_block(center, h * 0.47);
            }
        }
    }
}

pub fn tile(i: i32, j: i32, detail: bool) -> Mesh {
    let spec = world::active();
    let mut m = Mesh::default();
    if spec.generator < 4 {
        return m;
    }
    let center = vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.);
    let nursery = reef_schools(spec.seed, i, j);
    let districts = tree_terraces();
    let mut field = Vec::with_capacity(300);
    // A 12 m guard band includes even the tallest neighbouring kelp
    // envelopes at the closest approach of a perimeter fish route.
    let halo = if spec.generator >= 5 {
        if detail {
            4
        } else {
            3
        }
    } else if detail {
        3
    } else {
        0
    };
    for z in -halo..16 + halo {
        for x in -halo..16 + halo {
            for slot in 0..if spec.generator >= 5 { 3 } else { 1 } {
                // Most families recruit independently. A minority have two cohorts.
                if slot == 2 && world::key(spec.seed, GROWTH, i * 16 + x, j * 16 + z, 31) % 5 > 1 {
                    continue;
                }
                if let Some(a) = plan(
                    spec.seed,
                    i * 16 + x,
                    j * 16 + z,
                    slot,
                    spec.generator >= 5,
                    &nursery,
                ) {
                    if spec.generator >= 13 && a.p.y > 0.
                        && (a.dry_land_reserved(&districts) || crate::island::garrison::sites::street(a.p))
                    {
                        continue;
                    }
                    field.push(a);
                }
            }
        }
    }
    if spec.generator >= 9 {
        tableaux::arrange(spec.seed, i, j, &nursery, &mut field);
    }
    for &a in &field {
        if (a.p.x / 64.).floor() as i32 != i || (a.p.z / 64.).floor() as i32 != j {
            continue;
        }
        if a.form == Form::Garden {
            if let Some(b) = gardens::space(a, &field) {
                anchor(&mut m, &b, detail);
            }
        } else {
            anchor(&mut m, &a, detail);
        }
    }
    if detail {
        for s in nursery {
            let offset = s.center - center;
            if !(-32.0..32.0).contains(&offset.x) || !(-32.0..32.0).contains(&offset.z) {
                continue;
            }
            let mut group = Rng::new(world::key(spec.seed, TIDE, i, j, s.phase.to_bits() as u64));
            // Keep the deterministic growth corridors. Only some of them
            // carry fish, leaving room for solitary rays and passing pods.
            if spec.generator >= 5 {
                let base = if s.id >= 8 { 0.18 } else { 0.044 };
                if !group.chance(base + 0.73 * front(spec.seed, s.center)) {
                    continue;
                }
            }
            for k in 0..s.count {
                let a = s.phase + (k as f32 + group.sym() * 0.092) * 1.94 * s.size / s.r;
                let (rise, drift) = if s.count > 1 {
                    let split = (s.phase + k as f32 * GOLD).sin();
                    (0.26 * split + group.sym() * 0.20, group.sym() * 0.24)
                } else {
                    (0., 0.)
                };
                shoal::migrant(
                    &mut m,
                    s.id,
                    s.center + Y * rise,
                    a,
                    s.r + drift,
                    s.speed,
                    s.size * group.range(0.82, 1.08),
                )
            }
        }
        passage(&mut m, i, j, spec.seed, &field);
        pelagic(&mut m, i, j, spec.seed, &field);
        if spec.generator >= 5 {
            grazers(&mut m, i, j, spec.seed, &field);
        }
        drifters(&mut m, i, j, spec.seed, &field);
        if spec.generator >= 5 {
            runners(&mut m, spec.seed, i, j);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    #[test]
    fn current_front_has_quiet_stretches_and_blooms_at_each_depth() {
        for seed in [693417, 405, 2036] {
            for depth in [-4., -28., -75.] {
                let mut sparse = 0;
                let mut rich = 0;
                let mut bloom = 0;
                let mut calm = 0;
                for i in -40..40 {
                    for j in -40..40 {
                        let p = vec3(i as f32 * 11., depth, j as f32 * 11.);
                        let food = front(seed, p);
                        assert_eq!(food, front(seed, p));
                        sparse += usize::from(food < 0.01);
                        rich += usize::from(food > 0.76);
                        let spawn = bells(seed, p, 0);
                        bloom += usize::from(spawn > 0.31);
                        calm += usize::from(spawn < 0.04);
                    }
                }
                assert!(sparse > 1120 && rich > 370);
                assert!(calm > 2350 && bloom > 250);
            }
        }
    }
    use super::*;
    #[test]
    fn travelling_circuits_allow_separate_layers_and_clear_centres() {
        let visitor = Circuit {
            pivot: vec3(-134., -72., 872.),
            radius: 11.,
            guard: 4.,
        };
        let feeding = Circuit {
            radius: 3.,
            guard: 1.5,
            ..visitor
        };
        for (dx, dy, hit) in [
            (0., 0., false),
            (2., 0., false),
            (3., 0., true),
            (7., 5., true),
            (10., 6., false),
            (19., 0., true),
            (20., 0., false),
            (18., -4., false),
        ] {
            let school = Circuit {
                pivot: feeding.pivot + vec3(dx, dy, 0.),
                ..feeding
            };
            assert_eq!(visitor.intersects(school), hit);
            assert_eq!(school.intersects(visitor), hit);
        }
    }

    fn stalk(seed: u64, height: f32) -> Patch {
        Patch {
            colony: Some(ecology::Grove {
                cover: 0.9,
                canopy: 0.9,
                family: 0.21,
                age: 0.72,
                tone: seed as usize % 3,
                glow: 0.84,
                flow: -0.72,
                stand: forest::Stand {
                    crown: (seed % 2) as f32,
                    roots: (1 - seed % 2) as f32,
                    ..Default::default()
                },
            }),
            p: vec3(72.2, -height - 1.1, -93.8),
            slope: vec3(0.14, 0., -0.153),
            seed,
            bed: 2,
            form: Form::Kelp,
            h: height,
            r: 1.37,
            spread: 2.11,
        }
    }

    #[test]
    fn streamed_palms_clear_the_whole_terrace_and_cay() {
        // The court of 693417 and the farm apron of 405 both reached
        // beyond the native atoll. Use the actual world-oriented bounds.
        for (seed, p, rx, rz, turn) in [
            (693417, vec3(34.424744, 1.35, -115.32193), 56.1, 33.7, 1),
            (405, vec3(-207.77654, 1.35, 3.4534), 41.7, 43.3, 3),
        ] {
            let d = terrain::District { p, rx, rz, turn, kind: 0, island: 0 };
            let mut palm = stalk(seed, 10.);
            palm.form = Form::Palm;
            palm.spread = 5.1;
            palm.r = 5.1;
            for offset in [Vec3::ZERO, Vec3::X * rx, -Vec3::Z * rz, Vec3::Z * (rz + 4.)] {
                palm.p = p + offset;
                assert!(palm.dry_land_reserved(&[d]), "seed {seed}, root {:?}", palm.p);
            }
            palm.p = p + Vec3::Z * (rz + 15.);
            assert!(!palm.dry_land_reserved(&[d]));
            palm.p = terrain::lagoon::CENTRE + vec3(12., 1., 0.);
            assert!(palm.dry_land_reserved(&[d]));
            let mut underwater = stalk(seed, 2.);
            underwater.p = p.with_y(-4.);
            assert!(!underwater.dry_land_reserved(&[d]));
        }
    }

    #[test]
    fn sea_fan_webs_share_their_hinge_at_both_lods() {
        for seed in 1..=7 {
            let mut a = stalk(seed, 2.8);
            a.form = Form::Bough;
            a.bed = 2;
            for fine in [false, true] {
                let mut mesh = Mesh::default();
                anchor(&mut mesh, &a, fine);
                assert!(mesh.idx.iter().all(|&i| (i as usize) < mesh.vtx.len()));
                // Companion colonies on the flanks can have other phases.
                let mut fan = mesh
                    .vtx
                    .iter()
                    .filter(|v| v.mat == colonies::tissue(2) && v.motion[2] == 1.08);
                let phase = fan.next().expect("missing gorgonian").motion[1];
                for v in fan {
                    assert_eq!(v.motion[1], phase);
                    assert!(v.motion[0].is_finite() && (0.0..=0.26).contains(&v.motion[0]));
                    assert!(Vec3::from(v.p).is_finite());
                    assert!(Vec3::from(v.n).is_finite());
                }
            }
        }
    }

    #[test]
    fn shelf_contacts_follow_the_plates_but_fish_avoid_the_entire_canopy() {
        for form in [Form::Table, Form::Crown] {
            let mut patch = stalk(19, 2.9);
            patch.form = form;
            patch.bed = 1;
            for fine in [false, true] {
                let mut mesh = Mesh::default();
                anchor(&mut mesh, &patch, fine);
                let tile = clearance::build(&mesh);
                assert!(!tile.passable(patch.p, 0.19));
                let plates: Vec<_> = mesh
                    .vtx
                    .iter()
                    .filter(|v| v.mat == CORAL && v.motion[2] < 0.)
                    .map(|v| Vec3::from(v.p))
                    .collect();
                assert!(!plates.is_empty());
                assert!(plates.iter().step_by(7).all(|&p| !tile.passable(p, 0.19)));
                // A little above the upper shelf, where only the broad
                // animal reservation should remain.
                let &(tip, radius) = mesh.soft.last().unwrap();
                let above = tip + Y * (radius * 0.86);
                assert!(!tile.clear(above, 0.19));
                assert!(tile.passable(above, 0.19));
            }
        }
    }

    #[test]
    fn soft_canopy_stays_within_the_reserved_height_and_radius() {
        for seed in 1..=36 {
            for h in [2.2, 6.5, 10., 19.6] {
                let a = stalk(seed, h);
                let mut mesh = Mesh::default();
                anchor(&mut mesh, &a, true);
                assert!(mesh.vtx.len() > 300);
                assert!(mesh.soft.len() > 1);
                assert!(mesh.blocks.is_empty());
                let mut crown = 0f32;
                for v in mesh.vtx.iter().filter(|v| v.mat == KELP) {
                    let d = Vec3::from(v.p) - a.p;
                    assert_eq!(v.motion[..3], [a.p.x, a.p.z, 1. - a.p.y.min(0.)]);
                    assert!(Vec3::from(v.n).is_finite());
                    assert!(d.with_y(0.).length() <= a.spread);
                    assert!(d.y <= h + 0.05);
                    assert!((0.0..=1.).contains(&v.aux));
                    crown = crown.max(d.y);
                }
                assert!(crown > h * 0.93);
            }
        }
    }

    #[test]
    fn passing_school_clears_an_animated_crown() {
        let a = stalk(75, 5.);
        let guard = 0.95;
        let over = a.p + Y * (a.h + guard) + Vec3::X * 3.;
        assert!(a.near_orbit(over + Y * 0.95, 3., guard));
        assert!(!a.near_orbit(over + Y * 1.25, 3., guard));
        let raised = a.p + Y * (a.h + a.crown_gap() + guard + 0.04);
        let mut mesh = Mesh::default();
        anchor(&mut mesh, &a, true);
        let tile = clearance::build(&mesh);
        for t in 0..24 {
            assert!(tile.clear(raised + ray(t as f32 * TAU / 24.) * a.r * 0.82, guard));
        }
    }

    #[test]
    fn canopy_detail_preserves_stipe_locations_and_soft_volumes() {
        let a = stalk(75, 12.);
        let mut hi = Mesh::default();
        let mut lo = Mesh::default();
        anchor(&mut hi, &a, true);
        anchor(&mut lo, &a, false);
        assert_eq!(hi.soft, lo.soft);
        assert_eq!(hi.blocks, lo.blocks);
        assert!(hi.idx.len() > lo.idx.len());
        for m in [&hi, &lo] {
            let top = m
                .vtx
                .iter()
                .filter(|v| v.mat == KELP)
                .map(|v| v.p[1])
                .fold(f32::NEG_INFINITY, f32::max);
            assert!((top - a.p.y - a.h).abs() < 0.15);
            assert!(m.idx.iter().all(|i| (*i as usize) < m.vtx.len()));
        }
    }
}
