//! Specialist colonies growing out of exposed rock and the creases between
//! shoals. All selections are in world space. Clumps follow folded strata
//! across tile boundaries, with a smaller nursery near the mature crowns.
use super::*;
use crate::island::discoveries;

pub(super) struct Reef {
    seed: u64,
    center: Vec3,
    g: Rng,
    pub(super) sites: Vec<Site>,
}
impl Reef {
    pub(super) fn new(seed: u64, local: u64, i: i32, j: i32) -> Self {
        Self {
            seed,
            center: vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.),
            g: Rng::new(local ^ 0x6661756e615f6),
            sites: vec![],
        }
    }
    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        if n.y < -0.24 || a.y.min(b.y).min(c.y) > -1.65 {
            return;
        }
        let slope = 1. - ramp(0.48, 0.977, n.y);
        let count = (area * (0.135 + slope * 0.135) + self.g.f32()).min(12.) as usize;
        for _ in 0..count {
            let p = a.lerp(b.lerp(c, self.g.f32()), self.g.f32().sqrt());
            if p.y > -1.76 {
                continue;
            }
            let inland = 1. - ramp(828., 976., p.x.abs().max(p.z.abs()));
            let x = p.x * 0.56 - p.z * 0.83;
            let z = p.x * 0.83 + p.z * 0.56;
            let fold = vnoise2(x * 0.039, z * 0.033, self.seed as u32 ^ 0x3511);
            let mass = vnoise2(
                (x + p.y * 0.23) * 0.077 + fold,
                (z * 0.34 - p.y) * 0.187 + fold * 2.7,
                self.seed as u32 ^ 0x2e51,
            );
            let band = ramp(0.36, 0.76, 0.71 * mass + 0.29 * fold);
            if !self
                .g
                .chance((0.039 + 0.93 * band) * (0.39 + 0.28 * inland + 0.33 * slope))
            {
                continue;
            }
            let scale = (0.9 + self.g.f32().powf(1.49) * 2.36)
                * (0.68 + 0.34 * band)
                * (0.79 + 0.23 * inland + 0.19 * slope);
            self.sites.push(Site {
                p,
                n,
                scale,
                band,
                key: self.g.next_u64(),
            });
        }
    }
    pub(super) fn grow(
        mut self,
        m: &mut Mesh,
        occupied: &mut Occupied,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        let rank = |s: &Site| {
            s.scale * 0.23 + s.band * 0.62 + (1. - s.n.y) * 0.32 + (s.key as u16) as f32 / 36510.
        };
        self.sites
            .sort_unstable_by(|a, b| rank(b).total_cmp(&rank(a)));
        let start = m.vtx.len();
        let count = m.features.len();
        let mut poses = Vec::<(Vec3, f32)>::new();
        for Site {
            p, n, scale, key, ..
        } in self.sites
        {
            if m.vtx.len() - start > 79000 || m.features.len() - count >= 57 {
                break;
            }
            if occupied.intersects(p + n * 0.22, 0.14) || !terrain::safe(p + n * 0.35) {
                continue;
            }
            let env = habitat::sample(p + n * 0.41);
            let id = env.dominant();
            let growth = (id == 2).then(|| ecology::grove(self.seed, p, n, &env));
            // Fossils and clams need a ledge broad enough to support both
            // sides. A lone ammonite on a steep crest reads as perched stone.
            if (id == 6 && n.y < 0.81) || (id == 1 && n.y < 0.66) {
                continue;
            }
            let mut g = Rng::new(key);
            let up = (n + Vec3::Y * if id == 2 { 0.41 } else { 0.13 }).normalize();
            let right = if n.y.abs() < 0.98 {
                Vec3::Y.cross(n).normalize()
            } else {
                Vec3::X
            };
            let angle = g.range(-0.94, 0.94);
            let u = (right * angle.cos() + up.cross(right) * angle.sin()).normalize();
            let v = up.cross(u);
            let scale = match id {
                6 => scale * 0.74,
                1 => scale * 0.93,
                2 => {
                    scale
                        * growth.map_or(1., |g| (0.59 + 0.41 * g.age) * (1. - 0.51 * g.clearing()))
                }
                _ => scale,
            };
            let spacing = if id == 6 {
                1.89
            } else if id == 1 {
                1.10
            } else {
                0.71
            };
            for q in [scale, scale * 0.59] {
                if q < 0.62
                    || poses
                        .iter()
                        .any(|&(a, r)| a.distance_squared(p) < (r + q * spacing).powi(2))
                {
                    continue;
                }
                let mid = p + up * (0.42 * q);
                let r = q * 0.69;
                let d = mid - self.center;
                if mid.y + r > -0.65
                    || d.x.abs().max(d.z.abs()) + r > 31.91
                    || occupied.intersects(mid, q * 0.31)
                    || schools.iter().any(|s| s.overlaps(mid, r + 0.09))
                    || border(mid, r + 0.09)
                    || clearance::reserved(mid, r + 0.09)
                    || discoveries::bed_reserved(mid, r + 0.08)
                    || !clearance::resident_clear(mid, r)
                    || !terrain::safe(mid)
                    || !terrain::safe(p + up * q * 0.87)
                {
                    continue;
                }
                if matches!(id, 6 | 1)
                    && [u, -u, v, -v].iter().any(|&dir| {
                        let edge = p + dir * q * if id == 6 { 0.36 } else { 0.28 };
                        let (root, normal) = terrain::bed_contact(edge.x, edge.z);
                        normal.dot(n) < 0.88 || (root.y - edge.y).abs() > q * 0.062 + 0.036
                    })
                {
                    continue;
                }
                let patch = Colony {
                    p,
                    u: u * q,
                    v: v * q,
                    w: up * q,
                    phase: g.range(0., TAU),
                };
                let at = m.vtx.len();
                let ix = m.idx.len();
                match id {
                    0 => patch.moon(m),
                    1 => patch.clam(m),
                    2 => patch.kelp(m, growth.map_or(0, |g| g.tone)),
                    3 => patch.worms(m),
                    4 => patch.harp(m),
                    5 => patch.basket(m),
                    _ => patch.fossil(m),
                }
                // Reject a crown folded through the opposite bank of a narrow gully.
                if m.vtx[at..].iter().step_by(37).any(|a| {
                    let b = Vec3::from(a.p);
                    (b - p).dot(up) > q * 0.21 && !terrain::safe(b)
                }) {
                    m.vtx.truncate(at);
                    m.idx.truncate(ix);
                    continue;
                }
                if id != 6 && id != 1 {
                    soft_tissue(m, at, p);
                    m.soft_block(mid, r)
                } else {
                    m.block(p + up * q * 0.245, q * 0.47)
                }
                occupied.mark(mid, r);
                m.features.push((
                    p + up * q * [0.46, 0.29, 0.53, 0.5, 0.54, 0.49, 0.18][id],
                    // Look across a fan or valve, instead of along its thin edge.
                    match id {
                        4 => (up * 0.54 + v).normalize(),
                        1 => (up * 1.31 + v).normalize(),
                        2 | 5 => (up * 0.71 + v).normalize(),
                        6 => up,
                        _ => (up * 1.35 + v).normalize(),
                    },
                    q,
                    id,
                ));
                poses.push((p, q * spacing));
                break;
            }
        }
    }
}

// Local coordinates are multiples of the colony's adult size, z is
// outward from the attachment point. A transported frame avoids twists
// when a tendril curls around on itself.
struct Colony {
    p: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    phase: f32,
}
fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
fn ring(a: f32) -> Vec3 {
    vec3(a.cos(), a.sin(), 0.)
}
const H: Vec3 = Vec3::Z;
impl Colony {
    fn dir(&self, a: Vec3) -> Vec3 {
        self.u * a.x + self.v * a.y + self.w * a.z
    }
    fn tube(
        &self,
        m: &mut Mesh,
        rows: u32,
        cols: u32,
        base: u32,
        tip: u32,
        glow: f32,
        shape: impl Fn(f32) -> (Vec3, f32),
    ) {
        let mut right = Vec3::X;
        for i in 0..=rows {
            let t = i as f32 / rows as f32;
            let (p, r) = shape(t);
            let axis =
                (shape((t + 0.012).min(1.)).0 - shape((t - 0.012).max(0.)).0).normalize_or_zero();
            let side = axis.cross(right);
            let side = if side.length_squared() < 0.0001 {
                axis.any_orthonormal_vector()
            } else {
                side.normalize()
            };
            right = side.cross(axis);
            let tint = rgb(base).lerp(rgb(tip), t) * (0.79 + 0.21 * t);
            let start = m.vtx.len() as u32;
            for j in 0..cols {
                let a = j as f32 * TAU / cols as f32;
                let n = right * a.cos() + side * a.sin();
                polyp(
                    m,
                    self.p + self.dir(p + n * r),
                    self.dir(n).normalize(),
                    tint,
                    p.z.clamp(0., 1.),
                    glow * (0.07 + 0.93 * t * t * t),
                );
                if i > 0 {
                    let x = start + j;
                    let y = start + (j + 1) % cols;
                    m.quad(x - cols, y - cols, y, x)
                }
            }
        }
    }
    fn moon(&self, m: &mut Mesh) {
        self.tube(m, 7, 16, 0x302057, 0xffabdc, 0.47, |t| {
            (H * (0.39 * t - 0.045), 0.12 + 0.075 * (t * 5.).sin().abs())
        });
        for i in 0..36 {
            let a = i as f32 * 2.4 + self.phase;
            let l = (i % 7) as f32 / 6.;
            let tint = if i % 3 == 0 { 0x86fffb } else { 0xff96ee };
            self.tube(m, 11, 6, 0x7e49cd, tint, 1.31, |t| {
                let s = ring(a + 0.18 * (t * 6. + a).sin());
                let p = H * (0.25 + t * (0.26 + 0.37 * l) + 0.073 * (t * 5. + a).sin() * t)
                    + s * (0.073 + t * (0.47 - 0.32 * l));
                (
                    p,
                    0.039 * (1. - t) + 0.006 + 0.023 * (-((t - 0.912) * 16.).powi(2)).exp(),
                )
            });
        }
    }
    fn clam(&self, m: &mut Mesh) {
        crate::island::tidepool::shell(
            m,
            self.p,
            self.w,
            self.w.cross(self.v),
            self.w.length() * 0.93,
        );
    }
    fn kelp(&self, m: &mut Mesh, tone: usize) {
        let back = rgb([0x277255, 0x6e8c31, 0x9c4934][tone]);
        let glow = rgb([0xd0ec90, 0xfac14a, 0xff9669][tone]);
        let stems = if self.phase.sin() < -0.22 { 2 } else { 3 };
        for j in 0..stems {
            let a = j as f32 * TAU / stems as f32 + self.phase;
            let d = ring(a);
            let tall = (0.88 + 0.12 * (a * 1.8).sin()) * (1. - j as f32 * 0.12);
            let stem = |t: f32| {
                H * (t * tall - 0.052)
                    + d * ((0.18 + 0.07 * a.sin()) * t + 0.046 * (7. * t + a).sin())
            };
            self.tube(m, 13, 6, 0x623517, 0xffc644, 0.06, |t| {
                (stem(t), 0.031 - 0.021 * t)
            });
            let leaves = 5 + (3.7 * tall) as usize;
            for i in 0..leaves {
                let f = i as f32 / (leaves - 1) as f32;
                let start = stem(0.24 + f * 0.63);
                let out = ring(a + 2.39 * i as f32 + 0.41 * (a + f * 4.1).cos());
                let spread = 0.64 + 0.35 * (f * 3.14).sin();
                let side = H.cross(out);
                self.tube(m, 5, 6, 0x6a9822, 0xffcb3b, 0.21, |t| {
                    (
                        start + out * t * 0.056 + H * t * 0.048,
                        0.03 * (3.14 * t).sin() + 0.004,
                    )
                });
                for row in 0..=10 {
                    let t = row as f32 / 10.;
                    for k in -1..=1 {
                        let s = k as f32;
                        let z = t * (0.15 + 0.068 * f) + 0.044 * (t * 6.).sin();
                        let p = start
                            + out * (0.041 + t * 0.244 * spread)
                            + H * (z + 0.036 - 0.024 * s * s)
                            + side
                                * (s * 0.075 * (t * 3.14).sin() * (1. + 0.19 * (t * 16.).cos())
                                    + 0.031 * (t * 7. + a).sin() * t);
                        let n =
                            (H - out * (1. + 0.54 * (t * 6.).cos()) + side * s * 0.42).normalize();
                        let c = back.lerp(
                            glow,
                            (if k == 0 { 0.54 } else { 0.09 }) + 0.29 * t + 0.16 * f,
                        );
                        let id = polyp(
                            m,
                            self.p + self.dir(p),
                            self.dir(n).normalize(),
                            c,
                            p.z.max(0.),
                            0.08 * t,
                        );
                        if row > 0 && k > -1 {
                            m.quad(id - 4, id - 3, id, id - 1)
                        }
                    }
                }
            }
        }
    }
    fn worms(&self, m: &mut Mesh) {
        for i in 0..9 {
            let a = 2.4 * i as f32 + self.phase;
            let h = 0.72 - i as f32 * 0.045;
            let reach = ring(a) * 0.36 * (i as f32 / 8.).sqrt();
            let top = H * h + reach;
            self.tube(m, 10, 9, 0x6d3b36, 0xffdc96, 0.18, |t| {
                (
                    reach * (0.67 + 0.33 * t * t) + H * (t * (h + 0.071) - 0.071),
                    0.051 + 0.007 * (16. * t).sin(),
                )
            });
            for j in 0..13 {
                let d = ring(a + j as f32 * TAU / 13.);
                self.tube(
                    m,
                    4,
                    4,
                    0xb11221,
                    if j % 4 == 0 { 0xffce48 } else { 0xff4722 },
                    0.94,
                    |t| {
                        (
                            top + d * (0.021 + 0.117 * t * t) + H * (0.181 * t - 0.026 * t * t),
                            0.016 - 0.011 * t * t,
                        )
                    },
                );
            }
        }
    }
    fn harp(&self, m: &mut Mesh) {
        let arm = |a: f32, t: f32| {
            vec3(
                a * (0.052 + t * (0.69 - 0.24 * t)),
                0.095 * (a * 4. + t * 4. + self.phase).sin() * t,
                t * (0.96 - a * a * 0.41),
            )
        };
        self.tube(m, 8, 8, 0x5d1d38, 0xcd5055, 0.12, |t| {
            (H * (t * 0.41 - 0.069), 0.076 - 0.061 * t)
        });
        for i in -9..=9 {
            let a = i as f32 / 9.;
            self.tube(m, 15, 6, 0x8f123a, 0xff9865, 0.65, |t| {
                (arm(a, t), 0.023 - 0.014 * t)
            });
            if i > -9 {
                for j in 3..=10 {
                    let u = j as f32 / 10.7;
                    let end = arm(a, u);
                    let start = arm(
                        a - 1. / 9.,
                        u + 0.046 * if (i + j) % 2 == 0 { 1. } else { -1. },
                    );
                    self.tube(m, 2, 4, 0xff6758, 0xffcc71, 0.57, |t| {
                        (start.lerp(end, t), 0.007)
                    });
                }
            }
        }
    }
    fn basket(&self, m: &mut Mesh) {
        for side in [-1., 1.] {
            for j in 0..11 {
                let a = self.phase + TAU * j as f32 / 11.;
                self.tube(
                    m,
                    22,
                    5,
                    0x3c297d,
                    if side < 0. { 0xc486ff } else { 0x99ffff },
                    0.92,
                    |t| {
                        let r = 0.133 + 0.19 * t * t + 0.043 * (t * 6.).sin();
                        let angle = a + t * side * 2.38;
                        (
                            ring(angle) * r
                                + H * (t * (0.916 + 0.046 * (angle * 3.).cos() * t) - 0.03),
                            0.017 + 0.006 * (9. * t).cos(),
                        )
                    },
                );
            }
        }
        for j in 0..4 {
            let h = j as f32 * 0.052 + 0.75;
            self.tube(m, 40, 5, 0x468eff, 0x92ffff, 0.65, |t| {
                let angle = t * TAU;
                (
                    ring(angle) * (0.133 + 0.19 * h * h + 0.043 * (6. * h).sin())
                        + H * (h * (0.916 + 0.046 * (angle * 3.).cos() * h) - 0.03),
                    0.015,
                )
            });
        }
    }
    fn fossil(&self, m: &mut Mesh) {
        // An ammonite resting in its own limestone matrix. Radial mineral
        // bands widen with the outer whorl. The aperture has a recessed lip.
        // Coral limestone is partly buried and breaks into angular flakes.
        // Leave the outside of the spiral exposed. The mineral matrix
        // runs into the host rock well before its silhouette.
        let mut base = 0;
        for j in 0..=8 {
            let t = j as f32 / 8.;
            let start = m.vtx.len() as u32;
            for k in 0..31 {
                let a = k as f32 * TAU / 31.;
                let layer =
                    (a * 3. + self.phase).cos() * 0.065 + (a * 7. - self.phase).sin() * 0.029;
                let r = (1. - 0.997 * t * t) * (0.409 + layer);
                let lift =
                    0.036 * (a * 2. + self.phase).sin() + 0.031 * (a * 5. - self.phase).cos();
                let p = ring(a) * r + H * (-0.121 + 0.277 * t + lift * (1. - t));
                let dir = (ring(a) * (1. - t) + H * (0.4 + t)).normalize();
                let c = rgb(0x5d4635).lerp(rgb(0xcdac74), (t + layer * 1.6).clamp(0., 1.));
                polyp(m, self.p + self.dir(p), self.dir(dir).normalize(), c, t, 0.);
                if j > 0 {
                    let n = (k + 1) % 31;
                    m.quad(base + k, base + n, start + n, start + k)
                }
            }
            base = start;
        }
        let center = H * 0.133;
        let spiral = |t: f32| {
            let a = 12.2 * t + self.phase;
            let r = 0.034 * (t * 2.31).exp();
            center + ring(a) * r + H * (r * 0.17 * (a + self.phase).cos())
        };
        let mut old = 0;
        for i in 0..=152 {
            let t = (i as f32 / 150.).min(1.);
            let a = 12.2 * t + self.phase;
            let p = spiral(t);
            let rib = (t * 251.3).cos();
            let r = (0.032 + 0.115 * t * t) * (1. + 0.083 * rib) * if i == 152 { 0.01 } else { 1. };
            let c = if i > 150 {
                rgb(0x3c241a)
            } else {
                rgb(0xc07a3b).lerp(rgb(0xffefb7), 0.66 + 0.34 * rib)
            };
            let cur = m.vtx.len() as u32;
            for j in 0..14 {
                let v = j as f32 * TAU / 14.;
                let n = ring(a) * v.cos() + H * v.sin();
                polyp(
                    m,
                    self.p + self.dir(p + n * r),
                    self.dir(n).normalize(),
                    c,
                    t,
                    0.072,
                );
                if i > 0 {
                    let k = (j + 1) % 14;
                    m.quad(old + j, old + k, cur + k, cur + j);
                }
            }
            old = cur;
        }
    }
}
