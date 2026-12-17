//! The windward ridge and the leeward flats produce different tree silhouettes.
//! A tree's height, shape and branching use a local random stream. Moisture,
//! wind shelter and tree density are correlated over a much larger area.
use super::*;
use crate::island::upland::{self, Kind};

const STAND: u64 = 0x53484f414c535452;
const WOOD_LIMIT: usize = 474_000;

fn stem(
    m: &mut Mesh,
    p: Vec3,
    height: f32,
    trunk: f32,
    lean: Vec3,
    color: Vec3,
) -> impl Fn(f32) -> Vec3 {
    let bend = lean.cross(Y);
    let axis = move |t: f32| {
        p + height * (Y * (t - 0.038) + lean * t * t + bend * (0.21 * (t * PI * 1.66).sin()))
    };
    pipe(m, 10, BARK, 15, |t| {
        let r = trunk * (1.0 - 0.94 * t + 0.45 * (-17. * t).exp());
        (
            axis(t),
            r,
            color.lerp(rgb(0x485634), 0.48 * (1. - t).powi(4)),
            0.69 + 0.29 * t,
        )
    });
    for j in 0..13 {
        let t = 0.04 + 0.24 * j as f32 / height;
        m.block(axis(t), trunk * (1.09 - t * 0.82));
    }
    axis
}

// Tiers grow in uneven whorls. Each fans out on either side of a swept
// central branch, with older sprays dropping below the sunlit new growth.
fn pine(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, g: &mut Rng) {
    let base = m.vtx.len();
    let bark = rgb(0x754632);
    let lean = wind * g.range(0.018, 0.096);
    let axis = stem(m, p, h, h * 0.027, lean, bark);
    let tint = rgb([0x2c6753, 0x426c46, 0x4e7e65, 0x246054][g.below(4)]);
    let count = if h > 8.0 { 11 } else { 9 };
    let phase = g.f32() * TAU;
    let spread = h * g.range(0.18, 0.25);
    let crown = (2.12 / h + 0.08).clamp(0.24, 0.58);
    for k in 0..count {
        let fraction = k as f32 / count as f32;
        let reach = spread * (1. - fraction * 0.93).powf(0.66);
        let fresh = tint.lerp(rgb(0xb4cf69), fraction.powi(3) * 0.57);
        let many = 4 + g.below(3);
        for j in 0..many {
            let d = ray(phase + GOLD * k as f32 + TAU * j as f32 / many as f32 + g.sym() * 0.20);
            let side = d.cross(Y);
            let height = crown + (0.991 - crown) * fraction + g.sym() * 0.013;
            let root = axis(height);
            let length = reach * g.range(0.72, 1.16) * (1. + 0.16 * d.dot(wind));
            let tip = root + length * (d + Y * (0.20 * fraction - 0.22) + lean);
            let mid = root.lerp(tip, 0.61) - Y * (length * 0.104);
            twig(
                m,
                root,
                mid,
                0.026 * length,
                0.015 * length,
                bark,
                bark * 0.8,
                BARK,
            );
            let hue = fresh * g.range(0.77, 1.24) * (0.75 + fraction * 0.43);
            // The top whorls bear a second, drooping flush. A shorter
            // rachis fills the space below each bough on the windward side.
            if fraction > 0.38 {
                let shaft = height - 0.002;
                for s in [-1., 1.] {
                    let end = (d * 0.78 + side * s * 0.44) * length - Y * h * 0.087;
                    lamina(
                        m,
                        axis(shaft),
                        end,
                        side * length * 0.253,
                        length * 0.068,
                        hue * 0.82,
                        NEEDLE,
                        0.19,
                    );
                }
            }
            for k in 0..4 {
                let t = k as f32 * 0.25;
                let foot = root.lerp(mid, t).lerp(mid.lerp(tip, t), t);
                for sign in [-1., 1.] {
                    let front = foot
                        + length
                            * (side * sign * (0.33 - t * 0.23)
                                + d * 0.38
                                + Y * (0.03 + 0.30 * t - 0.39 * (1. - fraction)));
                    let width = (side - d * sign * 0.38) * length * (0.165 - 0.067 * t);
                    ribbon(
                        m,
                        foot,
                        front,
                        width,
                        Y * length * (0.045 + 0.13 * t),
                        hue * (0.87 + 0.31 * t),
                        0.19 + 0.09 * t,
                    );
                }
            }
            lamina(
                m,
                mid,
                tip - mid + Y * (0.17 * length),
                side * length * 0.127,
                length * 0.034,
                hue * 1.09,
                NEEDLE,
                0.21,
            );
        }
    }
    for k in 0..7 {
        let d = ray(k as f32 * GOLD);
        lamina(
            m,
            axis(0.975),
            (d * 0.045 + Y * g.range(0.011, 0.055)) * h,
            d.cross(Y) * 0.018 * h,
            h * 0.011,
            tint * 1.41,
            NEEDLE,
            0.18,
        );
    }
    mark_bark(m, base)
}

// The flat-headed savanna canopy casts a broad shadow without filling
// the grass beneath it. The lower half of the trunk remains branch free.
fn umbrella(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, g: &mut Rng) {
    let base = m.vtx.len();
    let bark = rgb(0x7e6550);
    let axis = stem(m, p, h, h * 0.045, wind * g.range(0.05, 0.18), bark);
    let palette = [0x6e943d, 0x98b03e, 0x788636, 0x95953b];
    let color = rgb(palette[g.below(4)]);
    let a = TAU * g.f32();
    for j in 0..7 {
        let d = ray(a + j as f32 * GOLD);
        let side = d.cross(Y);
        let root = axis(0.50 + 0.044 * j as f32);
        let end = axis(g.range(0.89, 0.99)) + d * h * g.range(0.31, 0.52);
        let elbow = root.lerp(end, 0.42) + h * (d * 0.11 - Y * 0.07);
        let join = |t: f32| root.lerp(elbow, t).lerp(elbow.lerp(end, t), t);
        pipe(m, 6, BARK, 5, |t| {
            (
                join(t),
                h * (0.024 - 0.019 * t),
                bark * (0.76 + t * 0.16),
                0.78 + 0.14 * t,
            )
        });
        for slot in -1..=1 {
            let base = join(if slot == 0 { 0.98 } else { 0.57 });
            let tip =
                end + side * h * slot as f32 * 0.18 + d * (0.07 * h) + Y * g.range(-0.02, 0.07) * h;
            twig(m, base, tip, h * 0.009, h * 0.003, bark, bark * 0.7, BARK);
            let ink = color * g.range(0.74, 1.13);
            for l in 0..10 {
                let spoke = ray(a + slot as f32 + l as f32 * GOLD);
                let span = h * g.range(0.12, 0.23);
                let rise = Y * (0.17 + 0.34 * g.sym());
                lamina(
                    m,
                    tip,
                    (spoke + rise) * span,
                    spoke.cross(Y) * span * 0.43,
                    h * 0.041,
                    ink * (0.92 + 0.16 * rise.y),
                    BROAD,
                    0.42,
                );
            }
        }
    }
    spray(m, axis(1.), wind, 0.17 * h, color, false, g);
    mark_bark(m, base)
}
fn mark_bark(m: &mut Mesh, first: usize) {
    for v in &mut m.vtx[first..] {
        if v.mat == BARK {
            v.motion[3] = -8.;
        }
    }
}

// Grow from an actual stem vertex instead of guessing at the bent trunk
// position. The longer strands stay above the walking envelope.
fn epiphytes(m: &mut Mesh, first: usize, p: Vec3, h: f32, orchid: bool, g: &mut Rng) {
    let bark_end = m.vtx.len();
    let step = 6 + g.below(3);
    for _ in 0..step {
        let v = m.vtx[first + g.below(bark_end - first)];
        let root = Vec3::from(v.p);
        if v.mat != BARK || root.y - p.y < 3.8 || root.y - p.y > h * 0.85 {
            continue;
        }
        let facing = Vec3::from(v.n).with_y(0.).normalize_or_zero();
        if facing == Vec3::ZERO {
            continue;
        }
        let ink = rgb(0x76b944).lerp(rgb(0x9eb161), g.f32());
        let length = (h * 0.15).clamp(0.72, 2.03);
        for i in 0..9 {
            let d = ray(GOLD * i as f32);
            let axis = d * 0.46 + facing * 0.72 + Y * (-0.56 + i as f32 * 0.18);
            let len = length * g.range(0.18, 0.41);
            lamina(
                m,
                root,
                axis * len,
                d.cross(Y) * len * 0.22,
                len * 0.18,
                ink * (0.6 + i as f32 * 0.07),
                BROAD,
                0.22,
            );
        }
        let blooms = if orchid { rgb(0xff86c2) } else { rgb(0xf78d33) };
        for k in 0..4 {
            let direction = ray(k as f32 * GOLD);
            let len = length * g.range(0.39, 0.88);
            let foot = root + facing * 0.021;
            let end = foot + facing * 0.19 + direction * 0.11 - Y * len;
            ribbon(
                m,
                foot,
                end,
                direction.cross(Y) * 0.023,
                Vec3::ZERO,
                ink * 0.81,
                0.09,
            );
            if orchid || k == 0 {
                for j in 0..3 {
                    flower(
                        m,
                        foot.lerp(end, 0.52 + j as f32 * 0.23),
                        0.11,
                        blooms,
                        g.f32() * TAU,
                    );
                }
            }
        }
    }
}

// A trunk can grow five metres below the trail and put a hardwood
// branch at eye level. Check the tree's final mesh against the actual
// tread before committing it, including any branches left by old palms.
fn obstructs(m: &Mesh, first: usize, isle: atoll::Island) -> bool {
    for v in &m.vtx[first..] {
        if v.mat != BARK {
            continue;
        }
        let p = Vec3::from(v.p);
        let (u, w) = isle.local(p);
        if !reserve(isle, u, w) {
            continue;
        }
        let clearance = p.y - terrain::floor(p.x, p.z);
        if !(-0.5..=2.55).contains(&clearance) {
            continue;
        }
        if sample(isle, u, w).trail > 0.18 {
            return true;
        }
    }
    false
}
pub(super) fn canopy(m: &mut Mesh, isle: atoll::Island) {
    use Kind::*;
    let first = m.vtx.len();
    let mut stems = Vec::<(Vec3, f32)>::new();
    let mut established = Vec::new();
    let mut instanced = 0;
    let pine_start = m.specimen_pines.len();
    let mut conifers = 0;
    let forest = upland::anchor(isle, 0);
    let pass = upland::anchor(isle, 3);
    let plain = upland::anchor(isle, 1);
    let wet = upland::anchor(isle, 5);
    let wind = ray(isle.phase);
    let diverse = world::active().generator >= 9;
    let islands = atoll::islands(isle.seed).len();
    let limit = if world::active().generator >= 10 {
        let extra = if islands <= 3 { 142_000 } else { 0 };
        710_000 + extra + ((isle.extent() - 80.) * 3180.) as usize
    } else if diverse {
        678_000 - 14900
    } else {
        WOOD_LIMIT - 7600
    };
    for i in 0..3800 {
        if m.vtx.len() - first + instanced > limit {
            break;
        }
        let mut g = Rng::new(pass_key(isle, STAND, i));
        let a = ray(g.f32() * TAU);
        let radial = g.f32().sqrt();
        let point = match i % 17 {
            0 | 1 => forest + a * radial * 15.,
            2 => wet + a * radial * 13.,
            3 | 4 => pass + a * radial * 18.,
            5 => plain + a * radial * 19.,
            6 if diverse => a * 27. * radial,
            6 => a * (isle.bowl + 3. + 8. * radial),
            _ => {
                a * (isle.bowl * isle.bowl
                    + radial * radial * ((isle.extent() - 4.).powi(2) - isle.bowl.powi(2)))
                .sqrt()
            }
        };
        let (u, v) = (point.x, point.z);
        if reserve(isle, u, v) || (u - 32.).abs() < 5.0 && (v.abs() - 41.).abs() < 6.7 {
            continue;
        }
        let Some((p, n)) = ground(isle.point(u, v, 0.), 0.80) else {
            continue;
        };
        let kind = upland::zone(isle, u, v).kind;
        if !super::tree_habitat(p, kind) {
            continue;
        }
        let cluster = vnoise2(
            (u - v * 0.34) * 0.113,
            (v + u * 0.34) * 0.113,
            world::mix(isle.seed ^ STAND) as u32,
        );
        let (chance, space) = match kind {
            CloudForest => (1.0, 1.94),
            FernGully => (0.88, 1.36),
            OrchidWood => (0.82, 1.76),
            PineRidge => (0.93, 1.55),
            AlpineMeadow => (0.066, 1.48),
            Crags => (0.18, 1.66),
            Savanna => (0.127, 3.08),
            Grassland => (0.037, 3.30),
            Wildflowers => (0.011, 3.30),
            PalmBay => (0.69, 1.61),
            SaltScrub => (0.099, 1.89),
            Dunes => (0.079, 1.85),
            CliffGarden | Limestone => (0.092, 1.52),
            Sinkhole => (0.23, 1.46),
        };
        let alpine = matches!(kind, PineRidge | AlpineMeadow | Crags);
        if n.y < if alpine { 0.68 } else { 0.76 } || !g.chance(chance * (0.27 + cluster * 1.42)) {
            continue;
        }
        if stems
            .iter()
            .any(|(q, r)| (*q - p).with_y(0.).length_squared() < (space + *r).powi(2))
        {
            continue;
        }
        let species = match kind {
            CloudForest => {
                [Species::Fig, Species::Fig, Species::RainTree, Species::Fern][g.below(4)]
            }
            FernGully | CliffGarden | Limestone | Sinkhole => Species::Fern,
            OrchidWood => {
                if g.chance(0.81) {
                    Species::OrchidTree
                } else {
                    Species::RainTree
                }
            }
            PalmBay | SaltScrub | Dunes => Species::Palm,
            _ => Species::RainTree,
        };
        let h = if alpine {
            if kind == PineRidge {
                g.range(5.8, 11.7)
            } else {
                g.range(4.2, 6.9)
            }
        } else if matches!(kind, Savanna | Wildflowers | Grassland) {
            g.range(6.3, 9.4)
        } else {
            match species {
                Species::Fig => g.range(12.1, 18.2),
                Species::RainTree => g.range(8.5, 13.6),
                Species::Fern => g.range(2.2, 5.7),
                Species::Palm => g.range(6.0, 12.5),
                Species::OrchidTree => g.range(6.2, 9.75),
            }
        };
        if ecology::reserved(p + Y * h * 0.37, h * 0.53) {
            continue;
        }
        let start = m.vtx.len();
        let (indices, blocks, soft) = (m.idx.len(), m.blocks.len(), m.soft.len());
        let form = if diverse {
            groves::canopy(m, p, n, h, kind, wind, &mut g)
        } else {
            groves::Canopy::Fallback
        };
        if matches!(form, groves::Canopy::Fallback) {
            if alpine {
                pine(m, p, h, wind, &mut g)
            } else if matches!(kind, Savanna | Wildflowers | Grassland) {
                umbrella(m, p, h, wind, &mut g)
            } else {
                tree(m, p, n, h, species, &mut g);
                if m.vtx.len() > start && matches!(kind, CloudForest | OrchidWood) {
                    epiphytes(m, start, p, h, kind == OrchidWood, &mut g);
                }
            }
        }
        if obstructs(m, start, isle) {
            m.vtx.truncate(start);
            m.idx.truncate(indices);
            m.blocks.truncate(blocks);
            m.soft.truncate(soft);
        } else if m.vtx.len() > start {
            stems.push((p, space));
            // Do this after acceptance. Keep the same stem collision spheres
            // and count the original footprint toward the placement budget.
            // Otherwise changing a display mesh would grow extra trees.
            if world::active().generator >= 11 {
                use groves::Canopy::{Bristle, Fir};
                if let Fir(height) | Bristle(height) = form {
                    conifers += 1;
                    let twisted = matches!(form, Bristle(_));
                    // Retain the oldest wind-sculpted trees on the
                    // exposed side of a ridge, young pines in its lee.
                    let exposure = n.dot(wind) + (p.x * 0.31 + p.z * 0.23).sin() * 0.46;
                    if let Some(tree) = woodland::study_pine(isle, p, n, height, wind, i) {
                        if !twisted || exposure > 0.08 {
                            if twisted {
                                // Keep the original collider count, refit
                                // the old contorted stem to the upright one.
                                let rings = &mut m.blocks[blocks..];
                                let count = rings.len() as f32;
                                for (j, (center, radius)) in rings.iter_mut().enumerate() {
                                    let t = (j as f32 + 0.5) / count;
                                    *center = p + height * (Y * t + wind * (0.055 * t * t));
                                    *radius = height * (0.035 - t * 0.026);
                                }
                            }
                            instanced += m.vtx.len() - start;
                            m.specimen_pines.push(tree);
                            m.vtx.truncate(start);
                            m.idx.truncate(indices);
                            m.tree_record(pass_key(isle, STAND, i), start, blocks, p, height, "Pine", Some(m.specimen_pines.len()-1));
                            continue;
                        }
                    }
                }
            }
            let name = match kind {
                PineRidge | Crags | AlpineMeadow => "Fir",
                PalmBay | Dunes | SaltScrub => "Palm",
                FernGully | CliffGarden | Limestone | Sinkhole => "Tree fern",
                Savanna | Grassland | Wildflowers => "Acacia",
                OrchidWood => "Orchid tree",
                _ => "Fig",
            };
            m.tree_record(pass_key(isle, STAND, i), start, blocks, p, h, name, None);
            established.push((start, m.vtx.len(), p, h, kind, i));
        }
    }
    if world::active().generator >= 11 {
        woodland::ridge(m, isle, pine_start, conifers);
        copse::dress(m, isle, &established);
        woodland::dress(m, isle, &established);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canopies_have_walkable_trunks_and_separate_silhouettes() {
        for seed in [0, 405, 2036, 693417, u64::MAX] {
            let mut g = Rng::new(seed);
            let mut m = Mesh::default();
            let root = Vec3::ZERO;
            let wind = ray(g.f32() * TAU);
            pine(&mut m, root, 10., wind, &mut g);
            let pine = m.vtx.len();
            let q = Vec3::X * 17.;
            umbrella(&mut m, q, 8., wind, &mut g);
            assert!((1500..5000).contains(&pine));
            assert!((1100..4200).contains(&(m.vtx.len() - pine)));
            for p in [root, q] {
                assert!(m.blocks.iter().any(|(x, r)| x.distance(p) < *r));
            }
            for v in &m.vtx {
                assert!(Vec3::from(v.n).is_normalized() && Vec3::from(v.p).is_finite());
                assert!(
                    (v.mat == BARK && v.motion[3] == -8.) || (v.mat == LEAF && v.motion[3] == -7.)
                );
            }
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
        }
    }
}
