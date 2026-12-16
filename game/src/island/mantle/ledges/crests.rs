//! Broken strings of mussels and short tidal growth along shallow ridges.
//! Each member uses the local triangle, including across a streaming edge.
use super::*;

pub(super) struct Wrack {
    seed: u32,
    random: Rng,
    sites: Vec<(Vec3, f32, u64)>,
}
impl Wrack {
    pub(super) fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }
    pub(super) fn new(seed: u64, local: u64) -> Self {
        Self {
            seed: seed as u32 ^ 0xa28151,
            random: Rng::new(local ^ 0xb36683d),
            sites: vec![],
        }
    }
    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        if n.y < 0.69 || a.y < -34.0 || a.y > -0.89 || !self.random.chance((area * 0.65).min(1.)) {
            return;
        }
        let p = a.lerp(b.lerp(c, self.random.f32()), self.random.f32().sqrt());
        if p.y > -0.96 {
            return;
        }
        // The inner arch and limestone tunnels also expose shallow
        // terraces. Keep only the upper surface, never a buried floor.
        if p.x.abs().max(p.z.abs()) < 257.
            && (terrain::bed_contact(p.x, p.z).0.y - p.y).abs() > 0.13
        {
            return;
        }
        let tide = vnoise2(0.13 * p.x - 0.04 * p.z, 0.13 * p.z + 0.04 * p.x, self.seed);
        let reef = vnoise2(p.x * 0.49, p.z * 0.49, self.seed ^ 0x1536);
        let bank = (0.76 * tide + 0.24 * reef).clamp(0., 1.);
        if bank < 0.30 && n.y > 0.94 {
            return;
        }
        self.sites.push((p, bank, self.random.next_u64()));
    }

    pub(super) fn grow(
        self,
        m: &mut Mesh,
        occupied: &mut Occupied,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        for (p, bank, seed) in self.sites {
            let mut rnd = Rng::new(seed);
            let at = |u: f32, v: f32| terrain::bed_contact(p.x + u, p.z + v).0.y;
            let (e, w, n, s) = (at(0.72, 0.), at(-0.72, 0.), at(0., 0.72), at(0., -0.72));
            let relief = (p.y - (e + w + n + s) * 0.25) * 4.;
            let rise = ramp(0.05, 0.53, relief);
            let patch = ramp(0.48, 0.75, bank);
            if !rnd.chance((rise * 0.91 + patch * 0.60).min(1.)) || occupied.intersects(p, 0.12) {
                continue;
            }
            let id = habitat::sample(p + Vec3::Y * 0.36).dominant();
            let along = vec3(n - s, 0., w - e).try_normalize().unwrap_or(Vec3::X);
            let side = along.cross(Vec3::Y);
            let span = rnd.range(0.42, 1.50) * (0.73 + rise * 0.41);
            let count = 3 + rnd.below(7);
            let (base, edge, glow) = tint(id, rnd.below(3));
            let tide = rnd.range(0., TAU);
            // A calm shoulder gives large clams enough space to open.
            // Group them in occasional beds, with only mussels on the
            // wave-scoured slopes and the deep reaches of the crest.
            let light = ramp(19., 7., -p.y);
            let shelter = ramp(0.28, 0.75, bank) * (0.45 + 0.55 * rise);
            let mut mature = Rng::new(seed ^ 0xd9ed2d55);
            let bed = mature.chance((0.25 + 0.56 * shelter) * light);
            for k in 0..count {
                let t = (k as f32 + rnd.f32()) * 2. / count as f32 - 1.;
                let slip = side * (0.11 * (3.4 * t + tide).sin() + rnd.sym() * 0.16);
                let q = p + along * t * span + slip;
                if (q.x / 64.).floor() != (p.x / 64.).floor()
                    || (q.z / 64.).floor() != (p.z / 64.).floor()
                {
                    continue;
                }
                let (root, normal) = terrain::bed_contact(q.x, q.z);
                if normal.y < 0.62 || root.y > -0.91 || (root.y - p.y).abs() > 0.41 {
                    continue;
                }
                let clam = bed && t.abs() < 0.67 && mature.chance(0.52);
                let h = if clam {
                    mature.range(0.41, 1.06) * (1. - 0.61 * t.abs())
                } else {
                    rnd.range(0.078, 0.27)
                        * (1.14 - 0.48 * t.abs())
                        * (0.71 + 0.34 * rise + 0.21 * patch)
                };
                let c = root + normal * (h * 0.29);
                let r = h * if clam { 0.78 } else { 1.14 };
                if occupied.intersects(c, h * if clam { 0.55 } else { 0.35 })
                    || !clearance::resident_clear(c, r)
                    || clearance::reserved(c, r)
                    || border(c, r)
                    || schools.iter().any(|o| o.overlaps(c, r))
                    || crate::island::discoveries::bed_reserved(c, r)
                {
                    continue;
                }
                let u = normal.any_orthonormal_vector();
                let v = normal.cross(u);
                if clam {
                    let turn = tide + 0.57 * mature.sym();
                    let u = u * turn.cos() + v * turn.sin();
                    let f = Face {
                        p: root,
                        n: normal,
                        u,
                        v: normal.cross(u),
                        scale: h,
                        base,
                        edge,
                        glow,
                    };
                    fluted(m, &f, &mut mature);
                } else if rnd.chance(0.34) {
                    let f = Face {
                        p: root,
                        n: normal,
                        u,
                        v,
                        scale: h * 1.08,
                        base: base * 0.74,
                        edge: edge * 0.80,
                        glow: glow * 0.55,
                    };
                    blades(m, f, Rng::new(rnd.next_u64()));
                } else {
                    let spin = tide + rnd.sym() * 0.94;
                    let long = u * spin.cos() + v * spin.sin();
                    let axis = normal.cross(long);
                    let ink = base.lerp(vec3(0.128, 0.187, 0.206), 0.55);
                    let tip = edge.lerp(vec3(0.79, 0.67, 0.47), 0.66);
                    shell(m, root, normal, long, axis, h, ink, tip);
                    // The exposed back is low, the foot is buried.
                    m.block(root + normal * (0.11 * h), h * 0.47);
                }
                occupied.mark(c, h * 0.45);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn shell(m: &mut Mesh, p: Vec3, n: Vec3, u: Vec3, v: Vec3, h: f32, ink: Vec3, tip: Vec3) {
    let rows = 7;
    let steps = 8;
    // Asymmetric valves, flared lips, and a bright raised dorsal seam.
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let arch = (t * std::f32::consts::PI).sin().max(0.).sqrt() * (0.54 + 0.49 * t);
        for k in 0..=steps {
            let a = (k as f32 / steps as f32 - 0.5) * 3.65;
            let ridge = if k == steps / 2 {
                0.90
            } else if j == rows - 1 {
                0.44
            } else {
                0.
            };
            let h0 = arch * a.cos();
            let pos = p + h
                * (u * (t - 0.47)
                    + v * (a.sin() * 0.34 * arch)
                    + n * (0.43 * h0 + 0.12 * t - 0.084));
            let normal = (n * a.cos() + v * a.sin() + u * ((t - 0.5) * 1.82)).normalize();
            let color = ink.lerp(tip, (0.24 + 0.72 * ridge) * arch) * (0.87 + 0.51 * h0);
            let at = polyp(m, pos, normal, color, 0.55 + 0.30 * h0, 0.);
            if j > 0 && k > 0 {
                m.quad(at - steps - 2, at - 1, at, at - steps - 1);
            }
        }
    }
}

// The newer shells share one hinge implementation with the small pearl beds.
fn fluted(m: &mut Mesh, f: &Face, _rnd: &mut Rng) {
    crate::island::tidepool::shell(m, f.p, f.n, f.u, f.scale * 0.94);
    for v in [-0.29, 0., 0.29] {
        m.block(
            f.p + f.scale * (f.u * v + f.n * 0.155),
            f.scale * (0.288 - 0.51 * v * v),
        );
    }
}
