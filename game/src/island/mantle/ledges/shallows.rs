//! Young fringing reefs. Broad currents make irregular, broken runs of
//! growth. Open water separates them. The tallest plant takes the oldest
//! holdfast, and smaller recruits follow downstream at uneven distances.
use super::*;
use crate::island::discoveries;

pub(super) struct Fringe {
    center: Vec3,
    seed: u64,
    rng: Rng,
    sites: Vec<Site>,
}

fn braid(seed: u64, p: Vec3) -> f32 {
    let along = p.x * 0.71 + p.z * 0.70;
    let across = p.x * -0.70 + p.z * 0.71 + p.y * 0.39;
    let current = vnoise2(along * 0.038, across * 0.046, seed as u32 ^ 0x47d879);
    let ledge = vnoise2(
        along * 0.079 + current * 0.7,
        across * 0.147 + current * 2.6,
        seed as u32 ^ 0x618fc,
    );
    let sand = vnoise2(
        along * 0.174 + across * 0.08,
        across * 0.238,
        seed as u32 ^ 0x46522,
    );
    ramp(0.30, 0.715, ledge * 0.59 + current * 0.22 + sand * 0.19)
}

impl Fringe {
    pub(super) fn new(seed: u64, local: u64, i: i32, j: i32) -> Self {
        Self {
            seed,
            center: vec3(64. * i as f32 + 32., 0., 64. * j as f32 + 32.),
            rng: Rng::new(local ^ 0x62617272696572),
            sites: Vec::new(),
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }
    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        if n.y < 0.57 || a.y.min(b.y).min(c.y) > -1.63 || a.y.max(b.y).max(c.y) < -38. {
            return;
        }
        let trials = (area * 0.151 + self.rng.f32()).min(8.) as usize;
        for _ in 0..trials {
            let p = a.lerp(b.lerp(c, self.rng.f32()), self.rng.f32().sqrt());
            if !(-38.0..-1.63).contains(&p.y) {
                continue;
            }
            let band = braid(self.seed, p);
            if band < 0.073 || !self.rng.chance(0.2 + 0.87 * band) {
                continue;
            }
            let scale = (1.30 + 2.82 * self.rng.f32().powf(1.04)) * (0.59 + 0.61 * band);
            self.sites.push(Site {
                p,
                n,
                scale,
                band,
                key: self.rng.next_u64(),
            });
        }
    }

    pub(super) fn grow(
        mut self,
        m: &mut Mesh,
        occ: &mut Occupied,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        let order = |s: &Site| 0.57 * s.band + ((s.key >> 24) as u16) as f32 / 65535.;
        self.sites
            .sort_unstable_by(|a, b| order(b).total_cmp(&order(a)));
        let mut grown = Vec::new();
        let start = m.vtx.len();
        let water = |center: Vec3, r: f32| {
            let d = center - self.center;
            center.y + r < -0.55
                && d.x.abs().max(d.z.abs()) + r < 31.95
                && !border(center, r)
                && !schools.iter().any(|s| s.overlaps(center, r))
                && !clearance::reserved(center, r)
                && clearance::resident_clear(center, r)
                && !discoveries::bed_reserved(center, r)
        };
        for Site {
            p,
            n,
            scale,
            band,
            key,
        } in self.sites
        {
            if m.vtx.len() - start > 71000 || grown.len() > 55 {
                break;
            }
            let id = habitat::sample(p + n * 0.31).dominant();
            if !matches!(id, 1 | 2 | 6) {
                continue;
            }
            let mut rng = Rng::new(key);
            let size = if id == 2 {
                1.12
            } else if id == 6 {
                0.88
            } else {
                1.
            };
            let span = (scale * size).min((-p.y - 0.79) * 0.74);
            let clearance = rng.range(1.7, 4.34) * (1.29 - band * 0.48);
            if span < 0.89 || too_near(&grown, p, clearance) || occ.intersects(p + n * 0.23, 0.23) {
                continue;
            }
            // Avoid filling every opening. Only established plants with space
            // overhead on a quiet bed can sprout a second generation.
            let axis = (n + Vec3::Y * 0.7).normalize();
            if occ.intersects(p + axis * span * 0.46, span * 0.42) {
                continue;
            }
            let grove = ecology::grove(self.seed, p, n, &habitat::sample(p + n * 0.41));
            if id == 1 && p.y > -22. && !rng.chance(0.04 + 0.93 * grove.cover) {
                continue;
            }
            let span = if id == 2 {
                span * (0.7 + 0.3 * grove.age) * (1. - 0.49 * grove.clearing())
            } else if id == 1 {
                span * (0.38 + 0.55 * grove.canopy)
            } else {
                span
            };
            let flow = grove.flow + rng.sym() * 0.61;
            let dir = vec3(flow.cos(), 0., flow.sin());
            let across = dir.cross(Vec3::Y);
            let frame = Frame {
                id,
                angle: flow,
                phase: rng.f32() * TAU,
                shade: if matches!(id, 1 | 2) {
                    grove.tone
                } else {
                    rng.below(3)
                },
            };
            if !frame.try_settle(m, occ, p, n, span, &water, false) {
                continue;
            }
            grown.push((p, clearance));
            let bend = rng.sym();
            for i in 0..(2 + rng.below(5)) {
                let t = rng.range(0.53, 1.76) * (1. + i as f32 * 0.12);
                let center =
                    p + span * (dir * t + across * (rng.sym() * 0.54 + bend * t * t * 0.19));
                let diff = center - self.center;
                if diff.x.abs().max(diff.z.abs()) > 31.85 {
                    continue;
                }
                let (root, normal) = terrain::bed_contact(center.x, center.z);
                if normal.y < 0.64 || (root.y - p.y).abs() > 1.34 || root.y > -1.18 {
                    continue;
                }
                if id == 1 && crate::island::lagoon::sample(self.seed, root).channel > 0.49 {
                    continue;
                }
                let q = span * rng.range(0.26, 0.78) * (1. - 0.26 * t);
                if q < 0.26 || occ.intersects(root + normal * q * 0.39, q * 0.42) {
                    continue;
                }
                let bud = Frame {
                    phase: rng.f32() * TAU,
                    angle: flow + rng.sym() * 0.62,
                    ..frame
                };
                bud.try_settle(m, occ, root, normal, q, &water, true);
            }
        }
    }
}

fn too_near(grown: &[(Vec3, f32)], p: Vec3, reach: f32) -> bool {
    grown
        .iter()
        .any(|(center, r)| center.distance_squared(p) < (r + reach).powi(2))
}

#[derive(Clone, Copy)]
struct Frame {
    id: usize,
    angle: f32,
    phase: f32,
    shade: usize,
}
impl Frame {
    fn try_settle(
        &self,
        m: &mut Mesh,
        occ: &mut Occupied,
        p: Vec3,
        n: Vec3,
        span: f32,
        water: &impl Fn(Vec3, f32) -> bool,
        young: bool,
    ) -> bool {
        let up = (n + Vec3::Y * 0.7).normalize();
        let center = p + up * (span * 0.42);
        let radius = span * 0.86 + 0.075;
        if !water(center, radius)
            || !terrain::safe(p + up * 0.34)
            || !terrain::safe(p + up * span * 0.85)
        {
            return false;
        }
        let head = m.vtx.len();
        let idx = m.idx.len();
        self.sprout(m, p, up, span, young);
        // The site may be in an undercut on the resident island. Cull the
        // complete organism if a frond touches the roof, never just its tip.
        if m.vtx[head..].iter().step_by(19).any(|v| {
            let q = Vec3::from(v.p);
            (q - p).dot(up) > span * 0.23 && !terrain::safe(q)
        }) {
            m.vtx.truncate(head);
            m.idx.truncate(idx);
            return false;
        }
        soft_tissue(m, head, p);
        m.soft_block(center, radius);
        occ.mark(center, span * 0.58);
        true
    }

    fn sprout(&self, m: &mut Mesh, p: Vec3, up: Vec3, span: f32, young: bool) {
        let perp = vec3(self.angle.cos(), 0., self.angle.sin());
        let u = up.cross(perp).normalize();
        let v = up.cross(u);
        let phase = self.phase;
        let local = |q: Vec3| p + (u * q.x + v * q.y + up * q.z) * span;
        let (base, tip, glow) = tint(self.id, self.shade);
        let shoot = |m: &mut Mesh,
                     rows: u32,
                     cols: u32,
                     color: Vec3,
                     light: Vec3,
                     curve: &dyn Fn(f32) -> (Vec3, f32)| {
            let mut prev = Vec3::X;
            for row in 0..=rows {
                let t = row as f32 / rows as f32;
                let (c, r) = curve(t);
                let axis =
                    (curve((t + 0.021).min(1.)).0 - curve((t - 0.021).max(0.)).0).normalize();
                let side = axis
                    .cross(prev)
                    .try_normalize()
                    .unwrap_or_else(|| axis.any_orthonormal_vector());
                let right = side.cross(axis);
                prev = right;
                let col = color.lerp(light, 0.18 * t + 0.82 * t.powi(3)) * (0.62 + 0.38 * t);
                let s = m.vtx.len() as u32;
                for k in 0..cols {
                    let a = k as f32 * TAU / cols as f32;
                    let normal = right * a.cos() + side * a.sin();
                    let normal_world = u * normal.x + v * normal.y + up * normal.z;
                    polyp(
                        m,
                        local(c + normal * r),
                        normal_world,
                        col,
                        c.z.clamp(0., 1.),
                        glow * t.powi(4),
                    );
                    if row > 0 {
                        let j = s + (k + 1) % cols;
                        m.quad(s + k - cols, j - cols, j, s + k)
                    }
                }
            }
        };

        if self.id == 2 {
            // Amber kelp. The blades grow out of floats along the stipe and
            // alternate toward the light. Each blade has a midrib and fluted edge.
            let leaf = base.lerp(tip, 0.53 + 0.18 * phase.sin());
            for i in 0..if young { 2 } else { 3 } {
                let a = phase + i as f32 * 2.2;
                let d = vec3(a.cos(), a.sin(), 0.);
                let age = 0.83 + 0.17 * (a * 1.19).cos();
                let stem = |t: f32| {
                    d * (t * (0.17 + 0.061 * a.sin()) + 0.042 * (6. * t + a).sin())
                        + vec3(
                            0.,
                            -0.147 * t * t,
                            age * (0.94 - i as f32 * 0.091) * t - 0.048,
                        )
                };
                shoot(m, 10, 5, base * 0.57, leaf, &|t| {
                    (stem(t), 0.019 - 0.016 * t)
                });
                let count = if young { 6 } else { 11 };
                for j in 0..count {
                    let q = j as f32 / (count - 1) as f32;
                    let node = stem(0.14 + q * 0.78);
                    let b = 2.5 * j as f32 + a;
                    let out = vec3(b.cos(), b.sin(), 0.);
                    let side = Vec3::Z.cross(out);
                    let length =
                        (0.68 + 0.32 * (3.1 * q).sin()) * (0.83 + 0.17 * (b + phase).cos());
                    if !young {
                        shoot(m, 4, 5, base, vec3(1., 0.68, 0.12), &|t| {
                            (
                                node + (out + Vec3::Z) * 0.037 * t,
                                0.019 * (t * 3.14).sin() + 0.004,
                            )
                        });
                    }
                    for h in 0..=7 {
                        let t = h as f32 / 7.;
                        let wave = (t * 7. + b).sin();
                        let ease = (3.14 * t).sin();
                        let center = node
                            + length
                                * (out * t * 0.211
                                    + Vec3::Z * (t * (0.21 + 0.07 * q) + ease * 0.073)
                                    + side * 0.045 * wave * t);
                        for k in -1..=1 {
                            let s = k as f32;
                            let rib = (0.064 * ease + 0.005) * (1. + 0.218 * (t * 15. + a).sin());
                            let pos = center
                                + side * rib * s
                                + Vec3::Z * s * (0.064 * ease * wave - 0.019 * s);
                            let normal = (Vec3::Z - out * (1. + (t * 3.14).cos())
                                + side * (s * 0.6 - wave * 0.9))
                                .normalize();
                            let color = if k == 0 {
                                leaf.lerp(tip, 0.58)
                            } else {
                                base.lerp(leaf, t * 0.86)
                            };
                            let index = polyp(
                                m,
                                local(pos),
                                u * normal.x + v * normal.y + up * normal.z,
                                color * (0.71 + 0.29 * t),
                                pos.z.clamp(0., 1.),
                                glow * t * t * 0.37,
                            );
                            if h > 0 && k > -1 {
                                m.quad(index - 4, index - 3, index, index - 1)
                            }
                        }
                    }
                }
            }
        } else if self.id == 1 {
            // Staghorn thickets. A shallow crown has spare, asymmetrical forks.
            // The ends lighten from the warm living pigment to bone-white tips.
            let head = Vec3::Z * 0.12;
            let light = tip.lerp(vec3(1., 0.94, 0.77), 0.63);
            let pigment = base.lerp(vec3(0.96, 0.29, 0.17), 0.26);
            shoot(m, 5, 7, base * 0.43, pigment, &|t| {
                (Vec3::Z * (t * 0.27 - 0.06), 0.116 - t * 0.045)
            });
            for i in 0..if young { 6 } else { 10 } {
                let a = i as f32 * 2.4 + phase;
                let d = vec3(a.cos(), a.sin(), 0.);
                let side = Vec3::Z.cross(d);
                let broad = 0.52 + 0.47 * (a * 0.84).sin();
                let arm = |t: f32| {
                    head + d * (0.043 + broad * (0.35 * t + 0.079 * (t * 3.14).sin()))
                        + side * (0.038 * (a + t * 6.).sin() * t)
                        + Vec3::Z * t * (0.68 - 0.21 * broad + 0.088 * (4.51 * a).sin())
                };
                shoot(m, 8, 6, pigment, light, &|t| {
                    (arm(t), 0.049 - 0.026 * t - 0.021 * t.powi(24))
                });
                for j in 0..if young { 2 } else { 4 } {
                    let q = 0.23 + j as f32 * 0.179;
                    let direction = if j % 2 == 0 { 1. } else { -1. };
                    let child = arm(q);
                    let split =
                        side * direction * (0.074 + 0.044 * (a * 2.31 + q).cos()) + d * 0.063;
                    shoot(m, 4, 5, pigment, light, &|t| {
                        (
                            child + Vec3::Z * (0.193 * t) + split * t * (1.74 - 0.74 * t),
                            0.027 - 0.009 * t - 0.016 * t.powi(16),
                        )
                    });
                }
            }
        } else {
            // Rust-red sea fans nestle among the masonry. An open asymmetric
            // framework carries gilded branchlets with light, stippled tips.
            let bronze = base.lerp(vec3(0.86, 0.36, 0.18), 0.34);
            let light = tip.lerp(vec3(1., 0.68, 0.36), 0.54);
            shoot(m, 6, 8, base * 0.4, bronze, &|t| {
                (Vec3::Z * (t * 0.31 - 0.061), 0.075 - 0.047 * t)
            });
            let count = if young { 4 } else { 7 };
            for j in -count..=count {
                let q = j as f32 / count as f32;
                let rise = 0.81 - 0.28 * q * q + 0.064 * (q * 14. + phase).cos();
                let rib = |t: f32| {
                    vec3(
                        q * (0.03 + 0.44 * t) + 0.026 * t * (q * 5. + t * 9. + phase).sin(),
                        0.13 * t * (q * 3.7 + phase + t * 1.2).sin(),
                        0.066 + rise * t,
                    )
                };
                shoot(m, 10, 5, bronze, light, &|t| {
                    (rib(t), 0.025 - t * 0.016 - 0.007 * t.powi(12))
                });
                for k in 0..5 {
                    let r = 0.37 + 0.138 * k as f32;
                    let arc = if k % 2 == 0 { -1. } else { 1. };
                    let tip = rib(r)
                        + vec3(
                            arc * 0.07,
                            0.037 * (phase + r * 6.).sin(),
                            0.073 - 0.03 * q * q,
                        );
                    shoot(m, 3, 4, bronze, light, &|t| {
                        (
                            rib(r).lerp(tip, t) + Vec3::X * t * (1. - t) * arc * 0.062,
                            0.011 - t.powi(4) * 0.008,
                        )
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colonies_leave_uneven_corridors() {
        let mut quiet = 0;
        let mut rich = 0;
        let mut close = 0;
        for i in 0..64 {
            for j in 0..64 {
                let p = vec3(i as f32 * 1.7 - 61., -8., j as f32 * 1.7 - 51.);
                let cover = braid(696, p);
                quiet += usize::from(cover < 0.17);
                rich += usize::from(cover > 0.81);
                close += usize::from((cover - braid(696, p + Vec3::X * 0.61)).abs() < 0.24);
                assert_eq!(braid(696, p), cover);
            }
        }
        assert!(
            quiet > 350 && rich > 350 && close > 3000,
            "{quiet} {rich} {close}"
        );
        let anchor = (Vec3::X, 2.3);
        assert!(too_near(&[anchor], Vec3::X * 5., 2.));
        assert!(!too_near(&[anchor], Vec3::X * 5., 1.5));
    }
    #[test]
    fn young_and_mature_crowns_fit_their_fish_reservations() {
        let root = vec3(-2., -5., 13.);
        let mut sizes = std::collections::BTreeSet::new();
        for i in 0..768 {
            let shape = Frame {
                id: [1, 2, 6][i % 3],
                angle: i as f32 * 0.407,
                phase: i as f32 * 0.71,
                shade: i % 3,
            };
            let up = vec3((i as f32).sin() * 0.46, 1., (i as f32).cos() * 0.39).normalize();
            let mut m = Mesh::default();
            shape.sprout(&mut m, root, up, 1., i % 2 == 0);
            sizes.insert(m.vtx.len());
            assert!(m.idx.len() > 100);
            assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
            for v in &m.vtx {
                let distance = Vec3::from(v.p).distance(root + up * 0.42);
                assert!(distance <= 0.86, "{} {distance}", shape.id);
                assert!(Vec3::from(v.n).is_normalized());
            }
        }
        assert_eq!(sizes.len(), 6);
    }
}
