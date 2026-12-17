//! Shell banks follow the high-water line and the mouths of shallow cuts.
//! They settle in groups on the finished sand. None blocks the swimmer.
use super::*;
use crate::{
    island::lagoon,
    util::{hash2, smoothstep as fade},
};

#[derive(Clone, Copy)]
enum Shell {
    Scallop,
    Cowrie,
    Dollar,
}

#[derive(Clone, Copy)]
pub(super) struct Pocket {
    pub(super) p: Vec3,
    along: Vec3,
    strand: bool,
}

fn tidal(seed: u64, p: Vec3) -> bool {
    lagoon::inlet(seed, p) > 0.53 || habitat::column(p.x, p.z).weights[1] > 0.45
}

pub(super) fn pockets(i: i32, j: i32, seed: u64) -> Vec<Pocket> {
    let origin = v(64. * i as f32, 0., 64. * j as f32);
    let mut out = Vec::<Pocket>::new();
    for k in 0..492 {
        let mut g = Rng::new(world::key(seed, 0x7862616e6b, i, j, k));
        let x = origin.x + g.range(0.52, 63.48);
        let z = origin.z + g.range(0.52, 63.48);
        let (p, n) = terrain::bed_contact(x, z);
        if !(-6.4..0.69).contains(&p.y)
            || n.y < 0.878
            || !tidal(seed, p)
            || out.iter().any(|a| a.p.distance_squared(p) < 3.95 * 3.95)
            || (terrain::floor(x, z) - p.y).abs() > 0.083
        {
            continue;
        }
        let bed = lagoon::sample(seed, p);
        let strand = bed.beach > 0.44;
        let flood = 0.12 * bed.channel + 0.36 * bed.shoal + 0.08 * (1. - bed.garden);
        if !strand && !g.chance(flood) {
            continue;
        }
        // On the wet beach, waves leave debris along the contour. Offshore,
        // shell hash settles parallel to the local flow through the cut.
        let contour = n.cross(Y);
        let along = if strand && contour.length_squared() > 0.0006 {
            contour.normalize()
        } else {
            bed.flow
        };
        out.push(Pocket { p, along, strand });
        if out.len() >= 26 {
            break;
        }
    }
    out
}

// A double row of fine toe marks fans into a trail of paired divots.
// Sample the elevation at every footfall, even over a tile's sloping shore.
fn tracks(m: &mut Mesh, p: Vec3, f: Vec3, size: f32, g: &mut Rng, occupied: &clearance::Tile) {
    let sign = if g.chance(0.5) { 1. } else { -1. };
    let along = Y.cross(f).normalize_or_zero() * sign;
    if along == Vec3::ZERO {
        return;
    }
    let side = Y.cross(along);
    let curve = g.sym() * 0.48;
    let umber = rgb(0x73583e);
    let crest = rgb(0xcaaa7e);
    for k in 0..16 {
        let progress = k as f32 / 15.;
        let d = size * (0.97 + 0.29 * k as f32 + 0.032 * (k as f32 * 2.8).cos());
        let at = p + along * d + side * d * curve * progress;
        for s in [-1., 1.] {
            if g.chance(progress * 0.39) {
                continue;
            }
            let target = at + size * (side * (0.38 * s + g.sym() * 0.054) + along * 0.06 * s);
            let (q, n) = terrain::bed_contact(target.x, target.z);
            if (q.y - p.y).abs() > 0.15 + d * 0.31
                || n.y < 0.885
                || !occupied.clear(q, 0.05)
                || !clearance::resident_clear(q, 0.05)
                || (terrain::floor(q.x, q.z) - q.y).abs() > 0.045
            {
                return;
            }
            let u = n.cross(along + s * side * 0.53).normalize();
            let w = n.cross(u);
            let r = size * g.range(0.051, 0.073) * (1. - progress * 0.25);
            let center = m.v(
                q + n * 0.0016,
                n,
                umber.lerp(crest, progress * 0.62),
                SHELL,
                0.55 + 0.27 * progress,
            );
            for j in 0..=8 {
                let a = j as f32 * TAU / 8.;
                let d = u * a.cos() + 0.45 * w * a.sin() * (1. + 0.46 * a.cos());
                let i = m.v(
                    q + r * (d + n * (0.13 + 0.097 * a.sin())),
                    (n - d * 0.44).normalize(),
                    crest.lerp(umber, 0.22 * (1. - a.sin())),
                    SHELL,
                    0.77,
                );
                m.v(
                    q + r * (d * 1.35 - n * 0.13),
                    (n + d * 0.37).normalize(),
                    rgb(0xa98e69),
                    SHELL,
                    0.78,
                );
                if j > 0 {
                    m.tri(center, i - 2, i);
                    m.quad(i - 2, i - 1, i + 1, i);
                }
            }
        }
    }
}

pub(super) fn wash(
    m: &mut Mesh,
    pockets: &[Pocket],
    occupied: &clearance::Tile,
    paths: &[clearance::Orbit],
    mut taken: Vec<(Vec3, f32)>,
    i: i32,
    j: i32,
    seed: u64,
) {
    let trace = std::env::var_os("MOONVEIL_BENTHOS").is_some();
    for (k, &(p, f, size, id)) in occupied.fauna.iter().enumerate() {
        taken.push((p, (guard(id) + 0.36) * size));
        if id == 1 && p.y > -4.7 {
            let mut g = Rng::new(world::key(seed, 0x746f6573, i, j, k as u64));
            tracks(m, p, f, size, &mut g, occupied);
        }
    }
    let c = v((64 * i + 32) as f32, 0., (64 * j + 32) as f32);
    let mut count = 0;
    for (k, pocket) in pockets.iter().enumerate() {
        let mut g = Rng::new(world::key(seed, 0x77617368, i, j, k as u64));
        let width = g.range(0.73, 2.75);
        let twist = g.sym() * 0.36;
        let side = Y.cross(pocket.along);
        let target = if pocket.strand {
            8 + g.below(9)
        } else {
            4 + g.below(5)
        };
        let mut placed = 0;
        for m_idx in 0..target * 3 {
            let t = g.sym();
            let drift = g.sym() * 0.19 + t * t * twist;
            let sample = if m_idx == 0 {
                pocket.p
            } else {
                pocket.p + pocket.along * t * width + side * drift
            };
            if (sample - c).with_y(0.).abs().max_element() > 31.68 {
                continue;
            }
            let (p, up) = terrain::bed_contact(sample.x, sample.z);
            if up.y < 0.887
                || (p.y - pocket.p.y).abs() > 0.39
                || (terrain::floor(p.x, p.z) - p.y).abs() > 0.063
            {
                continue;
            }
            let (r, kind) = if placed == 0 && (pocket.strand || g.chance(0.71)) {
                (g.range(0.139, 0.22), Shell::Scallop)
            } else if g.chance(0.30) {
                (g.range(0.065, 0.125), Shell::Dollar)
            } else if g.chance(0.56) {
                (g.range(0.062, 0.153), Shell::Cowrie)
            } else {
                (g.range(0.045, 0.127), Shell::Scallop)
            };
            let radius = r * 1.08;
            if taken
                .iter()
                .any(|&(q, s)| p.distance_squared(q) < (radius + s + 0.012).powi(2))
                || !occupied.clear(p, radius)
                || !clearance::resident_clear(p, radius)
                || clearance::reserved(p, radius)
                || paths.iter().any(|a| a.overlaps(p, radius))
            {
                continue;
            }
            let u = up.any_orthonormal_vector();
            let w = up.cross(u);
            if (0..8).any(|a| {
                let t = a as f32 * TAU / 8.;
                let q = p + r * (u * t.cos() + w * t.sin());
                (terrain::bed_contact(q.x, q.z).0.y - q.y).abs() > r * 0.034
            }) {
                continue;
            }
            let first = m.vtx.len();
            shell(m, p, up, r, kind, &mut g);
            crate::island::salvage::shell(m, p, r, first);
            if trace && placed == 0 {
                eprintln!("Wrack {i} {j} {} {} {} {r}", p.x, p.y, p.z);
            }
            taken.push((p, radius));
            count += 1;
            placed += 1;
            if count >= 104 {
                return;
            }
            if placed >= target {
                break;
            }
        }
    }
}

#[test]
fn lagoon_shells_fit_flat_and_tilted_sand() {
    let mut g = Rng::new(65747);
    for n in [Y, v(0.32, 0.85, 0.22).normalize()] {
        for kind in [Shell::Dollar, Shell::Cowrie, Shell::Scallop] {
            let mut m = Mesh::default();
            let p = v(-2., -0.2, 0.8);
            shell(&mut m, p, n, 0.18, kind, &mut g);
            assert!(m.idx.len() > 750 && m.idx.len() % 3 == 0);
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            assert!(m.vtx.iter().any(|q| (Vec3::from(q.p) - p).dot(n) < 0.));
            assert!(m.vtx.iter().any(|q| (Vec3::from(q.p) - p).dot(n) > 0.01));
            for q in &m.vtx {
                assert!(Vec3::from(q.n).is_normalized());
                assert!(Vec3::from(q.p).distance(p) < 0.18 * 1.08);
                assert_eq!(q.mat, SHELL);
            }
        }
    }
}

// Build just the exposed portion of each shell. Its lower rim extends
// into the sand, even where the bank slopes toward deeper water.
fn shell(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, kind: Shell, g: &mut Rng) {
    let angle = g.f32() * TAU;
    let tangent = n.any_orthonormal_vector();
    let u = tangent * angle.cos() + n.cross(tangent) * angle.sin();
    let w = n.cross(u);
    let pearl = rgb(0xffebc6);
    let phase = g.f32() * TAU;
    let wash = g.range(0.01, 0.31);
    let sample = |m: &mut Mesh, x: f32, z: f32, y: f32, dir: Vec3, c: Vec3, ao| {
        let q = p + (u * x + w * z + n * y) * r;
        m.v(q, dir.normalize(), c.lerp(pearl, wash), SHELL, ao)
    };
    match kind {
        Shell::Scallop => {
            let c = rgb([0xd54a37, 0xdb812e, 0xe68f90, 0x903756, 0xb55632][g.below(5)]);
            let ribs = 10. + g.below(4) as f32;
            for j in 0..=10 {
                let t = j as f32 / 10.;
                let band = (phase + 23. * t + t * t * 13.).sin();
                for k in 0..=64 {
                    let s = k as f32 / 32. - 1.;
                    let a = s * 1.09;
                    let phi = s * PI * ribs;
                    let rib = 0.5 + 0.5 * phi.cos();
                    let outside = 1. - s.abs().powi(4);
                    let length =
                        (0.071 + 1.214 * t) * (1. - 0.30 * s * s) * (0.958 + 0.039 * rib * t);
                    let h = (0.265 + 0.088 * rib) * outside * (t * PI).sin();
                    let slope = (u * a.cos() - w * a.sin()) * phi.sin() * 0.78 * outside;
                    let normal = n + slope + (u * a.sin() + w * a.cos()) * (t - 0.45) * 1.8;
                    let glaze = (0.28 + 0.17 * band + 0.38 * rib * t + 0.32 * fade(0.81, 0.96, t))
                        .clamp(0., 1.);
                    let i = sample(
                        m,
                        a.sin() * length,
                        a.cos() * length - 0.53,
                        h - 0.046,
                        normal,
                        c.lerp(pearl, glaze),
                        0.68 + 0.22 * rib,
                    );
                    if j > 0 && k > 0 {
                        stitch(m, i, 65);
                    }
                }
            }
        }
        Shell::Cowrie => {
            let honey = rgb([0xe6a44f, 0xce764b, 0xd3c086][g.below(3)]);
            let coffee = rgb(0x51282a);
            let seed = (phase * 4096.) as u32;
            for j in 0..=15 {
                let t = j as f32 / 15.;
                let a = (t - 0.5) * PI;
                let y = a.sin();
                let b = a.cos() * (0.86 + 0.27 * y * y);
                for k in 0..=24 {
                    let theta = k as f32 / 24.;
                    let q = theta * 3.61 - 0.234;
                    let spot = hash2(j, k, seed);
                    let rim = fade(0.36, 0.03, q.sin());
                    let line = fade(0.64, 0.99, (y * 16. + phase + q.cos() * 1.1).sin());
                    let stripe = fade(0.031, 0.083, (theta - 0.50 + 0.028 * (y * 4.).sin()).abs());
                    let base = honey.lerp(pearl, (0.38 + 0.31 * line + 0.25 * rim).min(1.));
                    let stain = fade(0.65, 0.88, spot) * stripe * (1. - rim);
                    let normal = n * q.sin() * a.cos() + w * (y * 0.71) + u * q.cos() * a.cos();
                    let i = sample(
                        m,
                        q.cos() * b * 0.65,
                        0.96 * y,
                        q.sin() * b * 0.61 - 0.031,
                        normal,
                        base.lerp(coffee, stain),
                        0.68 + 0.29 * q.sin(),
                    );
                    if j > 0 && k > 0 {
                        stitch(m, i, 25);
                    }
                }
            }
        }
        Shell::Dollar => {
            let c = rgb(0xc18e60);
            let core = m.v(p + n * r * 0.15, n, pearl, SHELL, 0.84);
            let count = 60;
            for j in 1..=10 {
                let t = j as f32 / 10.;
                for k in 0..=count {
                    let a = TAU * k as f32 / count as f32;
                    let d = u * a.cos() + w * a.sin();
                    let arc = (2.5 * a).sin().abs();
                    let h = 0.15 - 0.191 * t.powi(3);
                    let z = ((t - 0.345) / 0.244).powi(2) + (arc / 0.43).powi(2);
                    let petals = fade(0.68, 0.12, (z - 1.).abs());
                    let pores = fade(0.174, 0.055, arc) * fade(0.17, 0.04, (t - 0.78).abs());
                    let width = 0.937 * t * (1. + 0.042 * (5. * a).cos() - 0.08 * pores);
                    let light =
                        (0.82 - 0.64 * petals + 0.065 * (phase + 43. * t).sin()).clamp(0., 1.);
                    let tint = c.lerp(pearl, light).lerp(rgb(0x612f1e), pores);
                    let idx = m.v(
                        p + (d * width + n * (h - 0.057 * pores)) * r,
                        (n + d * t * t * 0.78).normalize(),
                        tint,
                        SHELL,
                        0.91 - 0.3 * pores,
                    );
                    if k > 0 {
                        if j == 1 {
                            m.tri(core, idx - 1, idx);
                        } else {
                            stitch(m, idx, count + 1);
                        }
                    }
                }
            }
        }
    }
}
