//! Forest succession. Saplings grow in loose families along the margins,
//! small vines and lichens occupy actual bark, and lower patches continue
//! into exposed ground. These are flexible plants, with no added colliders.
use super::*;
use crate::island::{
    karst,
    upland::{self, Kind, Kind::*},
};
use canopy::{BEECH, CEDAR, FIR, IVY, LAUREL};

const REGROWTH: u64 = 0x4c45454657415244;
const BARK_LIFE: u64 = 0x4956594341525054;

// Live stems use the bark shading path. Only a mature tree registers
// trunk collision. A young plant bends out of the player's way.
fn stem(m: &mut Mesh, p: Vec3, q: Vec3, bend: Vec3, size: f32, ink: Vec3) {
    let start = m.vtx.len();
    pipe(m, 5, BARK, 4, |t| {
        (
            p.lerp(q, t) + bend * (4. * t * (1. - t)),
            size * (1. - 0.88 * t),
            ink * (0.78 + 0.34 * t),
            0.75 + t * 0.23,
        )
    });
    for v in &mut m.vtx[start..] {
        v.motion[3] = -8.;
    }
}

// Young trees retain lower dead twigs, a short leader, and unequal
// groups of last year's and this year's shoots. No two tiers align.
fn sapling_fir(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let phase = g.f32() * TAU;
        let weather = wind * g.range(0.04, 0.21);
        let leader = Y + weather + ray(phase) * 0.06;
        let wood = rgb(0x5e4125);
        let axis = |t: f32| p + leader * h * t;
        let shade = rgb(0x24473c).lerp(rgb(0x68752e), g.range(0.08, 0.79));
        let summer = shade.lerp(rgb(0xb6c961), g.range(0.22, 0.71));
        let spread = g.range(0.23, 0.39);
        let tiers = 5 + g.below(3);
        stem(m, p, axis(1.), Vec3::ZERO, h * 0.017, wood);
        for j in 0..tiers {
            let t = j as f32 / tiers as f32;
            let fall = g.range(0.14, 0.57);
            let age = 0.17 + t * 0.78;
            let count = 3 + g.below(3);
            for i in 0..count {
                let a = phase + GOLD * j as f32 + TAU * i as f32 / count as f32 + g.sym() * 0.27;
                let d = ray(a);
                let side = d.cross(Y);
                let root = axis(age + g.sym() * 0.033);
                let span =
                    h * spread * (1. - 0.72 * t) * g.range(0.71, 1.27) * (1. + 0.19 * d.dot(wind));
                let drift = span * (d + Y * (0.81 * t - 0.26) + weather);
                let tip = root + drift;
                let bend = Y * span * fall * (0.68 * t - 0.45);
                if j == 0 && g.chance(0.43) {
                    ribbon(m, root, tip, side * span * 0.032, bend, wood, 0.08);
                    continue;
                }
                let shade = shade.lerp(summer, 0.11 + 0.67 * t * t) * g.range(0.76, 1.13);
                canopy::shoot(m, root, tip, bend, side * span * 0.39, shade, CEDAR, g);
                // A branchlet begins precisely on the modelled midrib of
                // the parent (three segments, land on the two inner joints).
                for k in 0..if j + 2 >= tiers { 1 } else { 2 } {
                    let f = (k + 1) as f32 / 3.;
                    let sign = if k == 0 { -1. } else { 1. };
                    let start = root + drift * f + bend * (4. * f * (1. - f));
                    let dir = d * 0.37 + side * 0.43 * sign + Y * g.range(-0.29, 0.38);
                    let cross = dir.cross(Y).normalize_or_zero();
                    let fresh = shade.lerp(summer, 0.35);
                    canopy::shoot(
                        m,
                        start,
                        start + span * dir,
                        Y * span * 0.017,
                        cross * span * 0.15,
                        fresh,
                        FIR,
                        g,
                    );
                }
            }
        }
        for i in 0..5 {
            let d = ray(phase + i as f32 * GOLD);
            let s = axis(0.91 + i as f32 * 0.019);
            canopy::shoot(
                m,
                s,
                s + h * (d * 0.073 + Y * g.range(0.047, 0.132)),
                Vec3::ZERO,
                d.cross(Y) * h * 0.033,
                summer,
                FIR,
                g,
            );
        }
    });
}

// Woody whips and alternating pairs of broad, scalloped blades. Leave
// a gap in the centre of older shrubs and turn the tips into the light.
fn coppice(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, shade: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x434f5050);
        let phase = g.f32() * TAU;
        let forks = 4 + g.below(3);
        let gold = rgb(0xc8bc54);
        let bronze = rgb(0xb7632d);
        let bud = if g.chance(0.25) { bronze } else { gold };
        let wood = rgb(0x664630);
        for j in 0..forks {
            let along = ray(phase + j as f32 * GOLD);
            let len = h * g.range(0.47, 1.17);
            let base = p;
            let end =
                p + len * (Y * g.range(0.66, 1.02) + along * g.range(0.28, 0.74) + wind * 0.16);
            let bend = len * (wind * 0.04 - along * [0.27, 0.14, -0.08][form]);
            stem(m, base, end, bend, len * 0.016, wood);
            for k in 1..=4 {
                let t = k as f32 * 0.25;
                let root = base.lerp(end, t) + bend * (4. * t * (1. - t));
                let d = ray(phase + j as f32 * GOLD + g.sym() * 1.19);
                let wide = d.cross(Y);
                let size = len * g.range(0.23, 0.46) * [0.81, 1., 1.21][form];
                let c = shade.lerp(bud, 0.29 * t.powi(3)) * g.range(0.81, 1.24);
                let leaf = root + size * (d + Y * (t * 0.65 - 0.39));
                if k < 4 {
                    canopy::shoot(
                        m,
                        root,
                        leaf,
                        Y * size * 0.12,
                        wide * size * 0.41,
                        c,
                        LAUREL,
                        g,
                    );
                }
                for sign in [-1., 1.] {
                    let tip =
                        root + size * (d * 0.48 + wide * sign * 0.52 + Y * g.range(-0.25, 0.63));
                    let rib = (tip - root).cross(Y).normalize_or_zero();
                    canopy::shoot(
                        m,
                        root,
                        tip,
                        Y * size * 0.12,
                        rib * size * 0.28,
                        c,
                        BEECH,
                        g,
                    );
                }
            }
        }
    });
}

// A mat of sorrel and older, rusting leaves under a tree. Use a shared
// centre for each three-leaf whorl and rise above the tangent plane.
fn wood_sorrel(m: &mut Mesh, p: Vec3, n: Vec3, h: f32, tone: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x534f5252);
        let phase = g.f32() * TAU;
        let count = 3 + g.below(5);
        let colors = tone.lerp(
            rgb([0x66a964, 0xa1a640, 0xad683c][form]),
            g.range(0.16, 0.47),
        );
        for k in 0..count {
            let heading = phase + k as f32 * GOLD;
            let d = ray(heading);
            let side = d.cross(n).normalize_or_zero();
            let len = h * g.range(0.51, 1.29);
            let pivot =
                p + len * (side.cross(n) * [0.37, 0.58, 0.81][form] + n * g.range(0.63, 1.19));
            let c = colors * g.range(0.75, 1.18);
            ribbon(m, p, pivot, side * len * 0.022, -d * len * 0.09, c, 0.026);
            for i in 0..3 {
                let d = ray(heading + TAU * i as f32 / 3.);
                let w = n.cross(d).normalize_or_zero();
                let end = pivot + (w.cross(n) + n * 0.14) * len * 0.52;
                canopy::shoot(m, pivot, end, n * len * 0.087, w * len * 0.32, c, BEECH, g);
            }
        }
    });
}

// Moss trails follow a common gravity vector. Some plants carry leaflets,
// while on exposed fir branches the hanging shoots are nearly threadlike.
fn veil(m: &mut Mesh, root: Vec3, face: Vec3, span: f32, conifer: bool, g: &mut Rng) {
    let form = variety(root, 0x5645494c);
    let side = face.cross(Y);
    let c = if conifer {
        rgb(0x9aab78)
    } else {
        rgb(0x4f722b)
    };
    let drift = face * g.range(0.13, 0.32) + side * g.sym() * 0.11;
    for j in 0..4 {
        let length = span * ([0.83, 1., 1.17][form] - 0.17 * j as f32) * g.range(0.83, 1.09);
        let dir = drift + side * g.sym() * 0.14;
        let tremble = g.f32() * TAU;
        let curve = |t: f32| {
            root + length
                * (dir * (1. - (-t * 5.).exp()) - Y * t
                    + side * 0.041 * t * (t * 12. + tremble).sin())
        };
        let tint = c * g.range(0.68, 1.21);
        for k in 0..6 {
            let t = k as f32 / 6.;
            let pivot = curve(t);
            let tip = curve(t + 1. / 6.);
            let ink = tint * (0.62 + 0.47 * t);
            ribbon(
                m,
                pivot,
                tip,
                side * (0.009 - 0.004 * t) * length,
                Vec3::ZERO,
                ink,
                0.023,
            );
            let v = if k % 2 == 0 { -1. } else { 1. };
            let d = face * 0.74 + side * v * 0.68;
            if conifer {
                canopy::shoot(
                    m,
                    pivot,
                    pivot + (d * 0.08 - Y * g.range(0.19, 0.44)) * length,
                    side * length * 0.035,
                    face * length * 0.059,
                    ink,
                    canopy::FERN,
                    g,
                );
            } else if g.chance(0.86) {
                let size = length * g.range(0.074, 0.152);
                canopy::shoot(
                    m,
                    pivot,
                    pivot + (d - Y * 0.94) * size,
                    Y * size * 0.29,
                    d.cross(Y) * size * 0.72,
                    ink,
                    IVY,
                    g,
                );
            }
        }
    }
}

// Grow from the actual surface of the trunk. Sampling a few bark
// vertices per tree also handles palms, twisting fig roots and wind lean.
// The tree list and route tests have already been committed at this point.
pub(super) fn dress(
    m: &mut Mesh,
    isle: atoll::Island,
    stands: &[(usize, usize, Vec3, f32, Kind, u64)],
) {
    let start = m.vtx.len();
    for &(first, end, p, h, kind, i) in stands {
        if m.vtx.len() - start >= 57_000 {
            break;
        }
        let detail_start = m.vtx.len();
        let mut g = Rng::new(pass_key(isle, BARK_LIFE, i));
        let fir = matches!(kind, Crags | AlpineMeadow | PineRidge);
        if h < 3.6
            || !matches!(
                kind,
                CloudForest | FernGully | OrchidWood | PineRidge | Crags | AlpineMeadow | Sinkhole
            )
        {
            continue;
        }
        let low = g.range(0.75, 2.53);
        let high = h * g.range(0.43, 0.82);
        let mut lower = None;
        let mut upper = None;
        let mut best = 1.;
        let mut closest = 1.45;
        for _ in 0..134 {
            let v = m.vtx[first + g.below(end - first)];
            if v.mat != BARK {
                continue;
            }
            let q = Vec3::from(v.p);
            let Some(normal) = Vec3::from(v.n).with_y(0.).try_normalize() else {
                continue;
            };
            let level = q.y - p.y;
            let vertical = (level - low).abs();
            if vertical < best && level > 0.49 {
                lower = Some((q, normal));
                best = vertical;
            }
            let hanging = (level - high).abs();
            if hanging < closest && level > 3.38 {
                upper = Some((q, normal));
                closest = hanging;
            }
        }
        if let Some((root, normal)) = upper {
            if g.chance(if fir { 0.53 } else { 0.89 }) {
                let room = root.y - terrain::floor(root.x, root.z) - 2.83;
                if room > 0.65 {
                    let length = g
                        .range(0.74, if fir { 1.39 } else { 2.32 })
                        .min(room * 0.85);
                    veil(m, root, normal, length, fir, &mut g);
                }
            }
        }
        if let Some((root, normal)) = lower {
            let (x, z) = isle.local(root);
            if sample(isle, x, z).trail > 0.13 || fir {
                m.tree_detail(first, detail_start);
                continue;
            }
            let span = g.range(0.21, 0.64);
            let tint = rgb(0x48662d).lerp(rgb(0xa5bd46), g.range(0.03, 0.67));
            let side = normal.cross(Y);
            for k in 0..9 {
                let dir = normal + side * (k as f32 - 4.) * 0.46 + Y * g.range(-0.98, 0.79);
                let len = span * g.range(0.64, 1.31);
                let tip = root + dir.normalize_or_zero() * len;
                let style = if k % 3 == 0 { IVY } else { canopy::FERN };
                canopy::shoot(
                    m,
                    root,
                    tip,
                    Y * len * 0.17,
                    dir.cross(Y).normalize_or_zero() * len * 0.313,
                    tint * g.range(0.71, 1.07),
                    style,
                    &mut g,
                );
            }
        }
        m.tree_detail(first, detail_start);
    }
}

// A broken, shelter-seeking edge. Candidate families are sampled on both
// sides of trails and beyond the marked destinations. A single parent can
// nurse a few lower plants in its lee. Anchor each to its own triangle.
pub(super) fn populate(m: &mut Mesh, isle: atoll::Island) {
    let start = m.vtx.len();
    let mut instanced = 0;
    let wind = ray(isle.phase);
    let cross = wind.cross(Y);
    let salt = world::mix(REGROWTH ^ isle.seed ^ isle.id as u64) as u32;
    let budget = if atoll::islands(isle.seed).len() <= 3 {
        247_000
    } else {
        184_000
    };
    let mut occupied = Vec::<(Vec3, f32)>::new();
    for k in 0..2600 {
        if m.vtx.len() - start + instanced >= budget {
            break;
        }
        let mut g = Rng::new(pass_key(isle, REGROWTH, k));
        let heading = ray(g.f32() * TAU);
        let loc = match k % 10 {
            0..=4 => {
                let line = upland::trail(isle, g.below(9));
                let leg = g.below(7);
                let dir = (line[leg + 1] - line[leg]).cross(Y).normalize_or_zero();
                line[leg].lerp(line[leg + 1], g.f32()) + dir * g.sym().signum() * g.range(1.42, 6.4)
            }
            5..=8 => {
                let id = g.below(6);
                upland::anchor(isle, id) + heading * g.range(1.83, 16.61)
            }
            _ => heading * isle.extent() * g.f32().sqrt(),
        };
        let Some((centre, n)) = ground(isle.point(loc.x, loc.z, 0.), 0.68) else {
            continue;
        };
        let (u, v) = isle.local(centre);
        if n.y < 0.54 || karst::reserved(isle, u, v) {
            continue;
        }
        let site = sample(isle, u, v);
        if site.trail > 0.33 {
            continue;
        }
        let kind = upland::zone(isle, u, v).kind;
        let north = centre.dot(wind);
        let bank = centre.dot(cross);
        let damp = vnoise2(north * 0.13, bank * 0.27, salt);
        let colony = vnoise2(u * 0.16 + 0.8 * damp, v * 0.107 + 0.49 * damp, salt ^ 1);
        let (height, chance, conifer) = match kind {
            CloudForest | OrchidWood => (2.51, 0.98, false),
            FernGully | Sinkhole => (1.73, 0.91, false),
            Limestone | CliffGarden => (1.29, 0.75, false),
            PineRidge => (3.35, 0.91, true),
            Crags => (1.71, 0.59, true),
            AlpineMeadow => (1.23, 0.6, true),
            Wildflowers | Grassland => (0.61, 0.31, false),
            Savanna => (1.34, 0.39, false),
            PalmBay | SaltScrub | Dunes => (1.12, 0.51, false),
        };
        if !g.chance(chance * (0.17 + 1.18 * ramp(0.21, 0.76, colony))) {
            continue;
        }
        let ink = understory::color(kind).lerp(rgb(0x426339), 0.64 * damp);
        let size = height * (0.49 + 0.76 * colony) * g.range(0.68, 1.2);
        let size = if reserve(isle, u, v) || site.trail > 0.105 {
            size.min(0.66)
        } else {
            size
        };
        let margin = 0.21 + 0.29 * size;
        if occupied
            .iter()
            .any(|(p, r)| centre.distance_squared(*p) < (margin + *r).powi(2))
        {
            continue;
        }
        occupied.push((centre, margin));
        let companions = 2 + g.below(5);
        for member in 0..=companions {
            let t = member as f32 / companions as f32;
            let offset = (wind * (0.39 + g.sym() * 0.75) + cross * g.sym() * 0.74)
                * (0.42 + size * 0.52)
                * t.sqrt();
            let Some((q, n)) = ground(centre + offset, 0.56) else {
                continue;
            };
            if n.y < 0.57 || (q.y - centre.y).abs() > 0.98 || !super::tree_habitat(q, kind) {
                continue;
            }
            let (x, z) = isle.local(q);
            if karst::reserved(isle, x, z) {
                continue;
            }
            let trail = sample(isle, x, z).trail;
            if trail > 0.49 {
                continue;
            }
            let restricted = trail > 0.12 || reserve(isle, x, z);
            let p = q - Y * 0.021;
            let h = size * (1. - 0.49 * t);
            let tint = ink * g.range(0.75, 1.1);
            if member == 0 && !restricted {
                if conifer && g.chance(if kind == AlpineMeadow { 0.28 } else { 0.83 }) {
                    let (verts, indices, pins) = (m.vtx.len(), m.idx.len(), m.specimen_pines.len());
                    sapling_fir(m, p, h, wind, &mut g);
                    // Run the source sapling first. Its random draws feed
                    // the other members of this family, and its vertex
                    // cost is part of the island's placement budget.
                    if h > 1.32 {
                        if let Some(tree) = woodland::study_pine(isle, q, n, h, wind, k + 4096) {
                            instanced += m.vtx.len() - verts;
                            m.vtx.truncate(verts);
                            m.idx.truncate(indices);
                            m.specimen_pines.push(tree);
                        }
                    }
                    if h > 1.32 {
                        m.tree_record(
                            pass_key(isle, REGROWTH, k),
                            verts,
                            m.blocks.len(),
                            q,
                            h,
                            "Young fir",
                            (m.specimen_pines.len() > pins).then_some(pins),
                        );
                    }
                } else if kind == FernGully && g.chance(0.48) {
                    canopy::brake(m, p, h, false, &mut g);
                } else {
                    let verts = m.vtx.len();
                    coppice(m, p, h, wind, tint, &mut g);
                    if h > 1.60 {
                        m.tree_record(
                            pass_key(isle, REGROWTH, k),
                            verts,
                            m.blocks.len(),
                            q,
                            h,
                            "Sapling",
                            None,
                        );
                    }
                }
            } else if member == 1 && !restricted && conifer && g.chance(0.51) {
                sapling_fir(m, p, h * 0.43, wind, &mut g);
            } else if !conifer && g.chance(0.34 + damp * 0.36) {
                wood_sorrel(m, p, n, (h * 0.22).clamp(0.11, 0.33), tint, &mut g);
            } else if !restricted && damp > 0.52 && g.chance(0.69) {
                canopy::brake(m, p, (h * 0.51).min(0.86), false, &mut g);
            } else {
                tussock(
                    m,
                    p,
                    (h * 0.45).clamp(0.15, 0.51),
                    tint.lerp(rgb(0xbda053), 0.41),
                    &mut g,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn section(seed: u64) -> Mesh {
        let wind = ray(0.71);
        let green = rgb(0x637344);
        let mut m = Mesh::default();
        let mut g = Rng::new(seed);
        sapling_fir(&mut m, Vec3::ZERO, 2.41, wind, &mut g);
        coppice(&mut m, Vec3::X * 7., 2.1, wind, green, &mut g);
        wood_sorrel(
            &mut m,
            Vec3::Z * 8.,
            vec3(0.63, 0.74, 0.21).normalize(),
            0.37,
            green,
            &mut g,
        );
        veil(&mut m, Y * 4., wind, 1.34, true, &mut g);
        veil(&mut m, Y * 5., -wind, 2., false, &mut g);
        m
    }
    #[test]
    fn companion_plants_are_flexible_bounded_and_repeatable() {
        for seed in [405, 693417, 2036, 43, 0, u64::MAX] {
            let m = section(seed);
            let twin = section(seed);
            assert!(m.blocks.is_empty() && m.soft.is_empty());
            assert!((2000..6900).contains(&m.vtx.len()));
            assert_eq!(m.idx, twin.idx);
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            for (v, w) in m.vtx.iter().zip(twin.vtx) {
                assert_eq!(v.p, w.p);
                assert_eq!(v.motion, w.motion);
                assert!(Vec3::from(v.n).is_normalized());
                assert!(Vec3::from(v.p).is_finite() && Vec3::from(v.col).is_finite());
                assert!(
                    (v.mat == LEAF && v.motion[3] == -7.) || (v.mat == BARK && v.motion[3] == -8.)
                );
            }
            for kind in [IVY, BEECH, CEDAR, FIR, LAUREL] {
                assert!(m
                    .vtx
                    .iter()
                    .any(|v| v.mat == LEAF && v.motion[2].round() == kind));
            }
        }
    }
    #[test]
    fn young_trees_grow_from_fixed_feet_and_break_the_skyline() {
        let p = vec3(-172., 6., -11.);
        let mut heights = Vec::new();
        for seed in [405, 2036, 693417, 13] {
            let mut m = Mesh::default();
            sapling_fir(&mut m, p, 2.4, Vec3::X, &mut Rng::new(seed));
            let mut top = 0f32;
            let mut wide = 0f32;
            for v in &m.vtx {
                let rel = Vec3::from(v.p) - p;
                top = top.max(rel.y);
                wide = wide.max(rel.with_y(0.).length());
            }
            assert!((2.19..3.).contains(&top));
            assert!((0.47..2.9).contains(&wide));
            heights.push((top.to_bits(), wide.to_bits()));
        }
        heights.sort();
        heights.dedup();
        assert_eq!(heights.len(), 4);
    }
}
