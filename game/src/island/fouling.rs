//! Succession on ship timbers, broken masonry and abandoned machinery.
//! Sample real exposed triangles by area. Small recruits grow out of their face
//! normals so tilted hulls, overturned wings and undersides get their own growth.
use super::*;
use crate::util::{vnoise2, Rng, TAU};

fn tuft(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, g: &mut Rng, red: bool) {
    let (x, z) = n.any_orthonormal_pair();
    let lean = n.lerp(Vec3::Y, 0.42).normalize_or(n);
    let phase = g.f32() * TAU;
    let olive = if red {
        vec3(0.72, 0.28, 0.19)
    } else {
        vec3(0.25, 0.55, 0.21)
    };
    let tip = if red {
        vec3(0.94, 0.56, 0.35)
    } else {
        vec3(0.72, 0.83, 0.30)
    };
    for i in 0..(6 + g.below(6)) {
        let a = phase + 2.4 * i as f32;
        let d = x * a.cos() + z * a.sin();
        let b = n.cross(d);
        let s = r * g.range(0.46, 1.08);
        let roll = g.sym() * 2.8;
        let strand = lean * s * g.range(0.47, 0.92);
        let base = p - n * 0.012;
        for j in 0..=7 {
            let t = j as f32 / 7.;
            let curl = roll * t;
            let w = b * curl.cos() + d * curl.sin();
            let up = lean.cross(w).normalize_or(d);
            let spine = base
                + strand * (t * (1.21 - 0.38 * t))
                + s * d * ((0.54 + 0.14 * (a + 6. * t).sin()) * t * t + 0.07 * t);
            let width = s * (0.018 + 0.077 * (std::f32::consts::PI * t).sin().max(0.).sqrt());
            for k in [-1., 0., 1.] {
                let col =
                    olive.lerp(tip, t * t) * (0.64 + 0.31 * t + if k == 0. { 0.17 } else { 0. });
                let u = m.v(
                    spine + w * k * width + up * (0.36 * width * k * k),
                    (up - 0.6 * w * k).normalize_or(d),
                    col,
                    6.,
                    t,
                );
                m.motion([s * 0.27 * t * t, phase + 0.42 * a, 0.33, 0.]);
                if j > 0 && k > -1. {
                    m.quad(u - 4, u - 3, u, u - 1);
                }
            }
        }
    }
}
fn cups(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, g: &mut Rng, tube: bool) {
    let (x, z) = n.any_orthonormal_pair();
    let base = g.f32() * TAU;
    let col = if tube {
        vec3(0.79, 0.34, 0.115).lerp(vec3(0.60, 0.18, 0.44), g.f32())
    } else {
        vec3(0.77, 0.77, 0.61)
    };
    for i in 0..if tube { 4 } else { 7 } {
        let a = base + i as f32 * 2.4;
        let d = x * a.cos() + z * a.sin();
        let axis = (n + 0.46 * d).normalize();
        let center = p - n * 0.014;
        let h = r * g.range(0.53, 1.05);
        let width = h * if tube { 0.19 } else { 0.40 };
        for (j, (height, rad, lit)) in [
            (0., 1., 0.56),
            (0.65, 0.81, 0.9),
            (1., 0.79, 1.23),
            (1., 0.53, 1.06),
            (0.74, 0.29, 0.23),
            (0.71, 0.001, 0.10),
        ]
        .into_iter()
        .enumerate()
        {
            let mid = center + axis * (h * height) + d * (i as f32).sqrt() * width * 1.32 * height;
            for k in 0..=9 {
                let a = TAU * k as f32 / 9.;
                let q = x * a.cos() + z * a.sin();
                let ridge = 0.94 + 0.07 * (5. * a + base).cos();
                let normal = if j >= 3 {
                    n * 0.84 - q * 0.32
                } else {
                    q + n * 0.27
                };
                let v = m.v(
                    mid + width * rad * ridge * q,
                    normal.normalize_or(n),
                    col * lit * ridge,
                    6.,
                    height,
                );
                if j > 0 && k > 0 {
                    m.quad(v - 11, v - 10, v, v - 1);
                }
            }
        }
    }
}

// Dense lobes share a single attachment point. Each scroll turns up along
// a wave-crimped lip, with brighter margins on newly grown tissue.
fn foliose(m: &mut Mesh, p: Vec3, n: Vec3, r: f32, g: &mut Rng, red: bool) {
    let (mut x, mut y) = n.any_orthonormal_pair();
    // Tide-swept growth hugs an upright wall in a horizontal band.
    if n.y.abs() < 0.93 {
        x = n.cross(Vec3::Y).normalize();
        y = n.cross(x);
    }
    let phase = g.f32() * TAU;
    let (b, tip) = if red {
        (vec3(0.31, 0.064, 0.097), vec3(0.96, 0.45, 0.32))
    } else {
        (vec3(0.074, 0.216, 0.153), vec3(0.59, 0.78, 0.23))
    };
    let lobes = 3 + g.below(4);
    for lobe in 0..lobes {
        let turn = phase + lobe as f32 * 2.38 + g.sym() * 0.27;
        let span = g.range(0.6, 1.23);
        let reach = r * g.range(0.51, 0.99);
        let rise = g.range(0.28, 0.66);
        let start = m.vtx.len() as u32;
        let root = p - n * (reach * 0.048);
        for k in 0..=12 {
            let u = k as f32 / 6. - 1.;
            let a = turn + u * span;
            let dir = x * a.cos() + y * a.sin();
            let radial = 1. - 0.54 * u.powi(4)
                + 0.085 * (u * 9.3 + phase).sin()
                + 0.052 * (u * 16.1 - turn).cos();
            let curl = 0.17 * (a * 6. + phase).cos() + 0.048 * (a * 14. + turn).sin();
            for (j, t) in [0.052, 0.32, 0.57, 0.84, 0.96, 1.0].into_iter().enumerate() {
                let h = rise * t + (curl + 0.24) * t * t * t;
                let center = root + reach * (dir * (radial * t) + n * h);
                let surface = (n - dir * (0.21 + 0.53 * t * curl)).normalize();
                let c = b.lerp(
                    tip,
                    0.16 * t + 0.54 * t * t + if j == 5 { 0.24 } else { 0. },
                ) * (0.6 + 0.34 * t + 0.22 * curl);
                m.v(center, surface, c, 6., 0.22 + 0.51 * t);
                m.motion([
                    reach * 0.095 * (t - 0.32f32).max(0.).powi(2),
                    phase + turn,
                    0.3,
                    0.,
                ]);
                if k > 0 && j > 0 {
                    let i = start + k * 6 + j as u32;
                    m.quad(i - 7, i - 6, i, i - 1);
                }
            }
        }
    }
}

pub(super) fn colonize(m: &mut Mesh, first: usize, i: i32, j: i32) {
    let end = m.idx.len();
    if end <= first {
        return;
    }
    let seed = world::active().seed;
    let mut g = Rng::new(world::key(seed, 0x736574746c65, i, j, 0));
    let mut occupied = std::collections::HashSet::new();
    let mut count = [0usize; 4];
    let mut canvas = 0;
    for h in (first..end).step_by(3) {
        let a = m.vtx[m.idx[h] as usize];
        if a.mat != 4.25 {
            continue;
        }
        let style = a.motion[0] as i32;
        if a.motion[1] < 0. {
            canvas += 1;
            continue;
        }
        if !matches!(style, 18 | 20 | 21 | 22 | 27 | 28 | 31) {
            continue;
        }
        let b = m.vtx[m.idx[h + 1] as usize];
        let c = m.vtx[m.idx[h + 2] as usize];
        let base = Vec3::from(a.p);
        let ab = Vec3::from(b.p) - base;
        let ac = Vec3::from(c.p) - base;
        let area = ab.cross(ac).length() * 0.5;
        if !g.chance((area * if style == 22 { 1.2 } else { 3.1 }).min(1.)) {
            continue;
        }
        let u = g.f32().sqrt();
        let v = g.f32();
        let p = base + u * ab.lerp(ac, v);
        if p.y > -1.1 || p.y < terrain::rock_top(p.x, p.z) + 0.045 {
            continue;
        }
        let smooth = Vec3::from(a.n)
            .lerp(Vec3::from(b.n).lerp(Vec3::from(c.n), v), u)
            .normalize_or(Vec3::Y);
        // Smoothed normals on sculpted bevels can point into the adjacent
        // stone. Use the geometric face with the authored winding.
        let Some(face) = ab.cross(ac).try_normalize() else {
            continue;
        };
        let n = if face.dot(smooth) < 0. { -face } else { face };
        let cover = vnoise2(
            0.63 * p.x + 0.31 * p.y,
            0.68 * p.z - 0.34 * p.y,
            seed as u32 ^ 0xc48df7,
        );
        if cover + 0.093 * n.y < 0.38 || (n.y < -0.45 && cover < 0.68) {
            continue;
        }
        if occupied.len() >= 440 {
            break;
        }
        if !occupied.insert((p * 4.6).floor().as_ivec3()) {
            continue;
        }
        let age = (cover * 1.45).clamp(0.46, 1.);
        let shade = p.y < -36.;
        let mut r = age * g.range(0.22, 0.74) * (0.89 + 0.58 * cover);
        if style == 22 {
            r *= 0.57;
        }
        let kind = g.f32();
        let wall = style == 22 || n.y.abs() < 0.62;
        let red = shade || cover > 0.67 || n.y < -0.15;
        if kind < if wall { 0.42 } else { 0.18 } {
            count[3] += 1;
            foliose(m, p, n, (r * 0.65).min(0.36), &mut g, red);
        } else if !shade && n.y > -0.31 && kind < 0.54 {
            count[0] += 1;
            tuft(m, p, n, r.min(0.53), &mut g, red);
        } else if kind < 0.77 {
            count[1] += 1;
            cups(m, p, n, (r * 0.48).min(0.29), &mut g, true);
        } else {
            count[2] += 1;
            cups(m, p, n, (r * 0.21).min(0.115), &mut g, false);
        }
    }
    if std::env::var_os("MOONVEIL_HULL_LOG").is_some() {
        eprintln!(
            "Fouling {i} {j} blades {} sponges {} barnacles {} scrolls {} canvas {canvas}",
            count[0], count[1], count[2], count[3]
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn growth_is_anchored_and_finite() {
        let mut m = Mesh::default();
        let mut g = Rng::new(83474);
        for n in [
            Vec3::Y,
            Vec3::X,
            Vec3::NEG_Y,
            vec3(0.36, 0.13, -0.92).normalize(),
        ] {
            tuft(&mut m, Vec3::ZERO, n, 0.4, &mut g, false);
            cups(&mut m, Vec3::ZERO, n, 0.27, &mut g, true);
        }
        assert!(m
            .vtx
            .iter()
            .all(|v| Vec3::from(v.n).is_normalized() && Vec3::from(v.p).length() < 0.78));
        assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
    }
    #[test]
    fn scrolls_share_a_rigid_foot_below_the_masonry_face() {
        let center = vec3(12.6, -4.2, 7.5);
        for n in [
            Vec3::NEG_Y,
            Vec3::Y,
            Vec3::Z,
            vec3(-0.2, 0.8, -0.52).normalize(),
        ] {
            let mut m = Mesh::default();
            let mut g = Rng::new(78856);
            foliose(&mut m, center, n, 0.32, &mut g, false);
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            for lobe in m.vtx.chunks_exact(13 * 6) {
                for edge in lobe.chunks_exact(6) {
                    let root = &edge[0];
                    assert_eq!(root.motion[0], 0.);
                    assert!((Vec3::from(root.p) - center).dot(n) < 0.);
                    assert!((Vec3::from(edge[5].p) - center).dot(n) > 0.);
                    assert!(edge.iter().all(|u| Vec3::from(u.n).is_normalized()));
                }
            }
        }
    }
    #[test]
    fn anchored_sails_are_separate_from_rigid_hull() {
        for id in [0, 1] {
            let m = crate::scene::env::recovery::model(id, false);
            assert!(m.vertices.iter().filter(|v| v.sway[1] < -0.24).count() > 250);
            assert!(m.vertices.iter().filter(|v| v.sway[1] == 0.).count() > 1000);
            assert!(m
                .vertices
                .iter()
                .all(|v| (-1.001..=0.).contains(&v.sway[1])));
        }
    }
}
