//! Tall colonies compete for a contiguous patch. Members inherit a colour
//! and age distribution but take root and orient on their own bed triangles.
use super::*;
use glam::Mat3;
use std::f32::consts::PI;

const STRAINS: &[&[f32]] = &[
    &[0.75, 0.24, 0.18],
    &[0.77, 0.74],
    &[1.08, 0.96, 0.94, 0.92, 0.57],
    &[1.2, 0.58, 0.32, 0.22],
    &[0.98, 0.56, 0.34],
    &[0.55, 0.34, 0.28, 0.24, 0.21],
];

// Includes the wave displacement of the most flexible fronds.
const REACH: f32 = 0.68;
const MID: f32 = 0.48;

pub(super) fn grow(
    m: &mut Mesh,
    crowns: &mut ledges::Occupied,
    i: i32,
    j: i32,
    schools: &[clearance::Orbit],
    border: &impl Fn(Vec3, f32) -> bool,
) {
    let seed = world::active().seed;
    let center = vec3((64 * i + 32) as f32, 0., (64 * j + 32) as f32);
    let mut stands = Vec::<(Vec3, f32)>::new();
    let trace = std::env::var_os("MOONVEIL_GARDEN_LOG").is_some();
    let shelter = vnoise2(0.014 * center.x, 0.014 * center.z, seed as u32 ^ 0xa537);
    let quota = 5 + (shelter * 9.) as usize;
    for k in 0..134 {
        if stands.len() >= quota {
            break;
        }
        let mut g = Rng::new(world::key(seed, 0x746964616c71, i, j, k));
        let (p, n) = terrain::bed_contact(center.x + 29.9 * g.sym(), center.z + 29.9 * g.sym());
        if n.y < 0.54 || p.y > -2.28 || stands.iter().any(|&(q, r)| p.distance_squared(q) < r * r) {
            continue;
        }
        let id = habitat::sample(p + n * 0.4).dominant();
        let form = STRAINS[g.below(STRAINS.len())];
        let tint = g.below(3);
        let angle = g.range(0., TAU);
        let height = (g.range(2.58, 4.53) * [1., 0.85, 1.37, 0.91, 1.15, 1.13, 1.03][id])
            .min((-p.y - 0.78) * 0.74);
        let mut made = 0;
        for (s, &ratio) in form.iter().enumerate() {
            let h = height * ratio * g.range(0.9, 1.06);
            // A large sea fan or branching head needs a wider envelope
            // than a whip garden. Keep its placement independent of the
            // number of random samples used to build the crown.
            let ornate =
                world::mix(seed ^ 0xb41dc553 ^ k ^ ((i as u64) << 32) ^ ((j as u64) << 16)) % 5 < 3;
            let r = h * if ornate { 0.90 } else { REACH };
            for retry in 0..if s == 0 { 1 } else { 9 } {
                let (q, up) = if s == 0 {
                    (p, n)
                } else {
                    let a = angle + 2.39996 * s as f32 + 0.61 * g.sym() + 1.94 * retry as f32;
                    let separation = height * (form[0] + ratio) * g.range(0.73, 1.16);
                    let spot = p + radial(a) * separation;
                    let d = (spot - center).abs();
                    if d.x.max(d.z) > 31.8 {
                        continue;
                    }
                    terrain::bed_contact(spot.x, spot.z)
                };
                if up.y < 0.52 || (q.y - p.y).abs() > 0.83 * height || q.y + h * 1.17 > -0.48 {
                    continue;
                }
                let axis = up.lerp(Vec3::Y, 0.46).normalize();
                let mid = q + axis * h * MID;
                let d = (mid - center).abs();
                if d.x.max(d.z) + r > 31.96
                    || mid.x.abs().max(mid.z.abs()) + r > 998.
                    || crowns.intersects(mid, r)
                    || border(mid, r)
                    || schools.iter().any(|o| o.overlaps(mid, r))
                    || clearance::reserved(mid, r)
                    || !clearance::resident_clear(mid, r)
                    || super::super::discoveries::reserved(mid, r)
                    || (s > 0 && habitat::sample(q + up * 0.4).dominant() != id)
                    || (id == 1 && super::super::lagoon::sample(seed, q).channel > 0.44)
                    || (id == 4 && super::super::pacific::sample(seed, q).sand > 0.54)
                    || !terrain::sphere_clear(mid, 0.35 * h)
                    || !terrain::safe(q + axis * h * 0.95)
                {
                    continue;
                }
                let u = axis.cross(radial(angle + 0.65 * g.sym())).normalize();
                let frame = Mat3::from_cols(u, axis, u.cross(axis));
                let mut strain = Rng::new(world::key(seed, 0x626c6f6f6d, i, j, k * 8 + s as u64));
                if ornate {
                    let (base, edge, glow) = super::tint(id, tint);
                    let f = Face {
                        p: q,
                        n: axis,
                        u,
                        v: axis.cross(u),
                        scale: h * 0.96,
                        base,
                        edge,
                        glow,
                    };
                    let kind = coral::species(id, (k % 17) as f32 / 17., &mut strain);
                    coral::plant(m, &f, id, kind, &mut strain);
                    coral::publish(m, &f, id, kind);
                    m.block(q + axis * h * 0.18, h * if kind == 4 { 0.37 } else { 0.19 });
                } else {
                    blossom(m, id, q, frame, h, tint, &mut strain);
                }
                m.soft_block(mid, r);
                crowns.mark(mid, r);
                made += 1;
                break;
            }
            if made == 0 {
                break;
            }
        }
        if made > 0 {
            stands.push((p, height * g.range(2.45, 3.78)));
            if trace {
                eprintln!("Stand {id} {height} {} {} {} {made}", p.x, p.y, p.z);
            }
        }
    }
}

fn radial(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}

struct Colony {
    base: Vec3,
    tip: Vec3,
    glow: f32,
}
impl Colony {
    // Transport the cross-section along the spine rather than rebuilding it
    // from a fixed up vector. Horizontal branches can turn back on themselves.
    fn stem(&self, m: &mut Mesh, steps: u32, curve: impl Fn(f32) -> (Vec3, f32), hot: f32) {
        let mut x = (curve(0.02).0 - curve(0.).0)
            .normalize()
            .any_orthonormal_vector();
        let sides = 7;
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let (p, r) = curve(t);
            let (a, ra) = curve((t - 0.01).max(0.));
            let (b, rb) = curve((t + 0.01).min(1.));
            let axis = (b - a).normalize();
            let z = axis.cross(x).normalize();
            x = z.cross(axis);
            let row = m.vtx.len() as u32;
            for k in 0..sides {
                let angle = TAU * k as f32 / sides as f32;
                let dir = x * angle.cos() + z * angle.sin();
                let n = (dir - axis * ((rb - ra) / a.distance(b))).normalize();
                let edge = (0.6 * ramp(0.71, 1., t) + 0.24 * t) * hot;
                let c = self.base.lerp(self.tip, edge)
                    * (0.71 + 0.26 * t + 0.09 * (angle * 3. + 3. * t).cos());
                let v = polyp(m, p + dir * r, n, c, t, self.glow * edge);
                if j > 0 {
                    let w = row + (k + 1) % sides;
                    m.quad(v - sides, w - sides, w, v);
                }
            }
            if j == steps {
                let edge = (hot * 0.93).min(1.);
                let cap = polyp(
                    m,
                    p + axis * r * 0.74,
                    axis,
                    self.base.lerp(self.tip, edge),
                    1.,
                    self.glow * edge,
                );
                for k in 0..sides {
                    m.tri(row + k, row + (k + 1) % sides, cap);
                }
            }
        }
    }

    // A pleated, translucent blade. The central rib and the two growing
    // margins catch light separately. The edge rolls into a wave at the tip.
    fn blade(
        &self,
        m: &mut Mesh,
        path: impl Fn(f32) -> Vec3,
        across: Vec3,
        width: f32,
        phase: f32,
    ) {
        for j in 0..=9u32 {
            let t = j as f32 / 9.;
            let c = path(t);
            let axis = (path((t + 0.01).min(1.)) - path((t - 0.01).max(0.))).normalize();
            let front = axis.cross(across).normalize();
            let twist = 0.43 * (phase + t * 5.).sin();
            let side = front.cross(axis) * twist.cos() + front * twist.sin();
            let forward = axis.cross(side);
            let w = width * (0.068 + 0.92 * (PI * t).sin().max(0.).powf(0.59));
            for k in 0..=4u32 {
                let f = k as f32 * 0.5 - 1.;
                let curl = 0.43 + 0.29 * (phase + 13. * t + f).cos();
                let p = c + w * (side * f + forward * f * f * curl);
                let n = (forward - 2. * curl * f * side).normalize();
                let lip = if k == 0 || k == 4 {
                    0.52
                } else if k == 2 {
                    0.17
                } else {
                    0.
                };
                let edge = (lip + 0.31 * t) * t.sqrt();
                let col = self.base.lerp(self.tip, edge) * (0.7 + 0.3 * t);
                let v = polyp(m, p, n, col, t, self.glow * edge);
                if j > 0 && k > 0 {
                    m.quad(v - 6, v - 1, v, v - 5);
                }
            }
        }
    }
}

fn blossom(m: &mut Mesh, id: usize, root: Vec3, frame: Mat3, h: f32, tone: usize, g: &mut Rng) {
    let start = m.vtx.len();
    let (base, tip, glow) = tint(id, tone);
    let b = Colony {
        base: base * g.range(0.79, 1.12),
        tip,
        glow,
    };
    let y = Vec3::Y;
    let phase = g.range(0., TAU);
    let curl = g.range(0.56, 1.04);
    match id {
        0 => {
            // A double corolla with tall luminous stamens.
            b.stem(m, 12, |t| (y * (0.48 * t - 0.035), 0.062 - 0.027 * t), 0.45);
            for j in 0..14 {
                let d = radial(phase + 2.39996 * j as f32);
                let outer = j < 8;
                let span = if outer { 0.45 } else { 0.29 };
                let lift = if outer { 0.25 } else { 0.43 };
                let fold = g.range(0.05, 0.15);
                b.blade(
                    m,
                    |t| {
                        y * (0.4 + t * lift + fold * (t * PI).sin())
                            + d * (span * (0.06 + 0.89 * t) + 0.038 * (TAU * t).sin())
                    },
                    d.cross(y),
                    0.121,
                    phase + j as f32,
                );
            }
            for j in 0..7 {
                let d = radial(phase + TAU * j as f32 / 7.);
                let h = g.range(0.41, 0.56);
                b.stem(
                    m,
                    13,
                    |t| {
                        (
                            y * (0.42 + t * h) + d * (t * 0.14 + 0.04 * (t * TAU).sin()),
                            0.008 + 0.022 * (-290. * (t - 0.92).powi(2)).exp(),
                        )
                    },
                    1.13,
                );
            }
        }
        1 => {
            // Lobed vase sponges with a recessed throat and rolled lip.
            let tubes = 3 + g.below(3);
            for j in 0..tubes {
                let dir = radial(phase + TAU * j as f32 / tubes as f32);
                let height = if j == 0 { 0.94 } else { g.range(0.43, 0.78) };
                let spread = if j == 0 { 0.097 } else { g.range(0.21, 0.33) };
                let spine = |t: f32| y * (height * t - 0.021) + dir * spread * t;
                let sides = 24;
                for (j, (t, w)) in [
                    (0., 0.061),
                    (0.13, 0.064),
                    (0.32, 0.114),
                    (0.53, 0.128),
                    (0.69, 0.095),
                    (0.84, 0.111),
                    (0.97, 0.14),
                    (1., 0.132),
                    (1., 0.109),
                    (0.955, 0.096),
                    (0.68, 0.064),
                    (0.46, 0.002),
                ]
                .into_iter()
                .enumerate()
                {
                    let row = m.vtx.len() as u32;
                    for k in 0..sides {
                        let a = TAU * k as f32 / sides as f32;
                        let d = radial(a + 0.89 * t);
                        let flute = (a * 6. + phase).sin();
                        let p = spine(t)
                            + d * w * (1. + 0.13 * flute)
                            + y * 0.024 * t * (a * 3. + phase).cos();
                        let n = if j >= 9 {
                            -d
                        } else if j >= 7 {
                            y
                        } else {
                            d
                        };
                        let edge = ramp(0.71, 1., t) * (0.55 + 0.29 * flute);
                        let v = polyp(
                            m,
                            p,
                            n,
                            b.base.lerp(tip, edge) * (0.48 + 0.49 * t),
                            t,
                            glow * edge,
                        );
                        if j > 0 {
                            let next = row + (k + 1) % sides;
                            m.quad(v - sides, v, next, next - sides);
                        }
                    }
                }
            }
        }
        2 => {
            // Arching fern stipes with alternating pairs of broad blades.
            for j in 0..3 {
                let d = radial(phase + 2.39996 * j as f32);
                let side = d.cross(y);
                let lift = if j == 0 { 0.91 } else { g.range(0.51, 0.71) };
                let arch = if j == 0 { 0.11 } else { 0.33 };
                let spine = |t: f32| y * (lift * t - 0.03) + d * (arch * t * t);
                b.stem(m, 14, |t| (spine(t), 0.024 - 0.019 * t), 0.66);
                for k in 0..14 {
                    let t = 0.17 + 0.059 * k as f32;
                    let v = side * if k % 2 == 0 { 1. } else { -1. };
                    let size = (PI * t).sin().sqrt() * g.range(0.167, 0.258);
                    let start = spine(t);
                    b.blade(
                        m,
                        |s| {
                            start
                                + size
                                    * (v * s
                                        + y * (0.45 * s + 0.16 * s * s)
                                        + d * (0.27 * (s * PI).sin()))
                        },
                        d,
                        size * 0.215,
                        phase + 5. * t,
                    );
                }
            }
        }

        3 => {
            // White mineral tubes in a rising bouquet with vermilion gills.
            let tubes = Colony {
                base: vec3(0.69, 0.46, 0.34),
                tip: vec3(0.99, 0.91, 0.71),
                glow: 0.09,
            };
            for j in 0..6 {
                let d = radial(phase + 2.39996 * j as f32);
                let lift = if j == 0 { 0.74 } else { g.range(0.28, 0.6) };
                let spread = if j == 0 { 0.04 } else { g.range(0.17, 0.29) };
                let spine = |t: f32| y * (lift * t - 0.02) + d * (spread * t * (1.47 - 0.47 * t));
                tubes.stem(
                    m,
                    12,
                    |t| (spine(t), 0.034 + 0.005 * (t * 26.).cos() + 0.011 * t),
                    1.,
                );
                let throat = spine(0.975);
                for k in 0..6 {
                    let u = radial(phase + TAU * k as f32 / 6.);
                    let reach = g.range(0.126, 0.221);
                    b.blade(
                        m,
                        |t| {
                            throat
                                + u * (0.033 * t + 0.059 * t * t)
                                + y * (reach * t)
                                + d * 0.044 * t
                        },
                        u.cross(y),
                        0.028,
                        phase + 2. * k as f32,
                    );
                }
            }
        }
        4 => {
            // Antler coral. Flattened growing arms split on the seaward tips.
            b.stem(m, 9, |t| (y * (0.32 * t - 0.035), 0.105 - 0.045 * t), 0.35);
            for j in 0..6 {
                let d = radial(phase + j as f32 * 2.39996);
                let side = d.cross(y);
                let lift = g.range(0.25, 0.55);
                let start = 0.08 + j as f32 * 0.034;
                let spine =
                    |t: f32| y * (start + lift * t * t) + d * (0.34 * t + 0.044 * (PI * t).sin());
                b.stem(m, 11, |t| (spine(t), 0.07 - 0.052 * t), 0.94);
                for k in 0..4 {
                    let t = 0.36 + 0.168 * k as f32;
                    let u = side * if k % 2 == 0 { 1. } else { -1. };
                    let h = g.range(0.09, 0.166);
                    let foot = spine(t);
                    b.stem(
                        m,
                        6,
                        |s| {
                            (
                                foot + u * 0.134 * s + y * (h * s * s + 0.04 * s) + d * (0.035 * s),
                                0.036 - 0.026 * s,
                            )
                        },
                        1.07,
                    );
                }
            }
        }
        5 => {
            // Glass coral with luminous bulbs trailing from paired spirals.
            let turns = g.range(5.4, 9.1);
            for j in 0..2 {
                let dir = |t: f32| radial(phase + j as f32 * PI + turns * t);
                let spiral = |t: f32| {
                    y * (0.986 * t - 0.017) + dir(t) * (0.018 + 0.21 * (PI * t).sin() + 0.065 * t)
                };
                b.stem(m, 30, |t| (spiral(t), 0.038 - 0.03 * t), 0.91);
                for k in 0..10 {
                    let t = 0.23 + 0.078 * k as f32;
                    let foot = spiral(t);
                    let d = dir(t);
                    let drop = g.range(0.07, 0.15);
                    b.stem(
                        m,
                        12,
                        |s| {
                            (
                                foot + d * (0.117 * s + 0.05 * (s * PI).sin())
                                    + y * (0.032 * s - drop * s * s),
                                0.005 + 0.022 * (-242. * (s - 0.92).powi(2)).exp(),
                            )
                        },
                        1.23,
                    );
                }
            }
            for k in 0..10 {
                let t = 0.16 + 0.066 * k as f32;
                let span = 0.018 + 0.21 * (PI * t).sin() + 0.065 * t;
                b.stem(
                    m,
                    7,
                    |s| {
                        (
                            y * (0.986 * t - 0.017 + 0.028 * (s * PI).sin())
                                + radial(phase + turns * t) * (span * (2. * s - 1.)),
                            0.009,
                        )
                    },
                    0.49,
                );
            }
        }
        _ => {
            // Lyre-shaped gorgonian. A row of ascending branches carries
            // little paired leaflets, ochre and turquoise like aged bronze.
            let d = radial(phase);
            let side = d.cross(y);
            b.stem(m, 9, |t| (y * (0.22 * t - 0.031), 0.066 - 0.024 * t), 0.32);
            for j in -5..=5 {
                let w = j as f32 * 0.2;
                let span = 0.394 * w;
                let lift = g.range(0.72, 0.83) - 0.205 * w.abs();
                let spine = |t: f32| {
                    y * (0.136 + lift * t)
                        + d * (span * (1. - (1. - t).powi(3)))
                        + side * (0.039 * (PI * t).sin() + curl * 0.064 * t * w)
                };
                b.stem(m, 16, |t| (spine(t), 0.025 - 0.017 * t), 0.98);
                for k in 0..5 {
                    let t = 0.34 + 0.125 * k as f32;
                    let foot = spine(t);
                    let sign = if k % 2 == 0 { 1. } else { -1. };
                    b.blade(
                        m,
                        |s| {
                            foot + y * s * 0.083
                                + side * sign * (0.074 * s + 0.028 * (PI * s).sin())
                        },
                        d,
                        0.024,
                        phase + t * TAU,
                    );
                }
            }
        }
    }

    // Shared spatial bend weights keep the joints of detached submeshes
    // together. The rigid tips of antlers flex much less than fern blades.
    let flex = [0.049, 0.017, 0.098, 0.034, 0.009, 0.037, 0.058][id];
    for v in &mut m.vtx[start..] {
        let local = Vec3::from(v.p);
        let weight = local.y.clamp(0., 1.);
        v.p = (root + frame * local * h).into();
        v.n = (frame * Vec3::from(v.n)).into();
        v.aux = 0.42 + 0.58 * weight;
        v.motion = [
            root.x,
            root.z,
            0.0002 + h * flex * weight * weight,
            v.motion[3],
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seven_growth_forms_are_anchored_and_sheltered_during_sway() {
        let frame = Mat3::from_rotation_z(0.47);
        let root = vec3(922., -61., -533.);
        for id in 0..7 {
            for key in [1, 29, 121, 783, 3120, 71231] {
                let mut m = Mesh::default();
                let mut g = Rng::new(key);
                let h = g.range(0.43, 5.58);
                blossom(&mut m, id, root, frame, h, id % 3, &mut g);
                let center = root + frame.y_axis * h * MID;
                let mut hi = 0f32;
                let mut lo = 1f32;
                for v in &m.vtx {
                    let p = Vec3::from(v.p);
                    let y = (p - root).dot(frame.y_axis) / h;
                    hi = hi.max(y);
                    lo = lo.min(y);
                    assert!(p.distance(center) + v.motion[2] < REACH * h, "{id} {p:?}");
                    assert!(Vec3::from(v.n).is_normalized(), "{id} {:?}", v.n);
                }
                assert!(lo < 0. && hi > 0.69);
                assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            }
        }
    }

    #[test]
    fn cohorts_include_peers_and_multi_age_siblings() {
        assert!(STRAINS
            .iter()
            .any(|s| s.len() == 2 && (s[0] - s[1]).abs() < 0.12));
        assert!(STRAINS
            .iter()
            .any(|s| s.len() == 3 && s[1] < 0.3 && s[2] < 0.3));
        assert!(STRAINS
            .iter()
            .any(|s| s.len() == 5 && s[..4].iter().all(|&x| x > 0.88)));
    }
}
