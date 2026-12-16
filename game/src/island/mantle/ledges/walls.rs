//! Reef-building colonies take advantage of fractured rock. A bedding
//! plane collects thin terraces and a few much larger spreading fans.
//! Gaps between planes leave patches of the original wall exposed.
use super::*;

pub(super) struct Banks {
    seed: u32,
    center: Vec3,
    rng: Rng,
    sites: Vec<Site>,
    offered: usize,
}
impl Banks {
    pub(super) fn new(seed: u64, local: u64, i: i32, j: i32) -> Self {
        Self {
            seed: seed as u32 ^ 0x45535455,
            center: vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.),
            rng: Rng::new(local ^ 0x735f6a6f696e74),
            sites: Vec::new(),
            offered: 0,
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }
    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        if !(-0.68..0.965).contains(&n.y) {
            return;
        }
        let exposure = ramp(0.968, 0.44, n.y);
        let trials = (self.rng.f32() + area * (0.143 + 0.96 * exposure)).min(90.) as usize;
        for _ in 0..trials {
            let p = a.lerp(b.lerp(c, self.rng.f32()), self.rng.f32().sqrt());
            if !(-118.8..-1.31).contains(&p.y) {
                continue;
            }
            // Broad folds and thinner ribs run across triangle and tile seams.
            let along = p.x * 0.72 - p.z * 0.61;
            let roll = vnoise2(
                along * 0.114 + p.y * 0.07,
                p.z * 0.138 + p.y * 0.18,
                self.seed,
            );
            let dip = p.y * 0.85 + p.x * 0.155 + p.z * 0.18 + 4.37 * roll;
            let belt = 0.5 + 0.5 * (dip + 0.61 * (dip * 2.31).sin()).sin();
            let garden = vnoise2(
                p.x * 0.25 + p.z * 0.19 + p.y * 0.107,
                p.y * 0.35 - along * 0.23 + roll * 0.61,
                self.seed ^ 0x76c5,
            );
            let band = ramp(0.26, 0.78, 0.54 * garden + 0.46 * belt);
            if !self.rng.chance(0.12 + 0.83 * band) {
                continue;
            }
            let scale =
                (self.rng.range(0.79, 2.35) * (0.54 + 0.78 * band) * (0.66 + exposure * 0.42))
                    .min(2.74)
                    .min((-p.y - 0.64) * 0.76);
            if scale < 0.39 {
                continue;
            }
            let entry = Site {
                p,
                n,
                scale,
                band,
                key: self.rng.next_u64(),
            };
            self.offered += 1;
            if self.sites.len() < 1450 {
                self.sites.push(entry);
            } else {
                let k = self.rng.below(self.offered);
                if k < self.sites.len() {
                    self.sites[k] = entry;
                }
            }
        }
    }

    pub(super) fn grow(
        self,
        m: &mut Mesh,
        occupied: &mut Occupied,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        let mut branching = 0;
        for Site {
            p,
            n,
            scale,
            band,
            key,
        } in self.sites
        {
            if occupied.intersects(p + n * 0.095, 0.075) {
                continue;
            }
            let biome = habitat::sample(p + n * 0.41).dominant();
            // Keep sunlit shallows for the low beds. They need open
            // surfaces for kelp holdfasts and the spreading roots of grass.
            let interior = 1. - ramp(805., 941., p.x.abs().max(p.z.abs()));
            let reef = interior * (1. - ramp(0.52, 0.95, n.y));
            if p.y > -10.8 + reef * 6.5 && biome != 3 {
                continue;
            }
            let ember = biome == 3;
            let mut g = Rng::new(key);
            if !ember && !g.chance(0.47 + 0.41 * band) {
                continue;
            }
            // Larger banks occur in the dimmer water below the wave-scoured
            // lip. Their pigments and morphology track the available light.
            let dim = ramp(12., 36., -p.y);
            let deep = ramp(25., 72., -p.y);
            // Along sheltered runs, an occasional projecting spur casts
            // a shadow on the younger, more tightly packed tiers.
            let major = if ember { 1.24 } else { 1.02 + 0.19 * dim }
                + reef * ramp(0.31, 0.91, band) * (0.15 + 0.43 * (key as u16) as f32 / 65535.);
            // Adjacent tiles may have independent animal paths. Keep the
            // complete bank (including its outermost buds and stone lip)
            // in the region covered by this tile's animal reservations.
            let d = p - self.center;
            let room = 32. - d.x.abs().max(d.z.abs());
            let mut span = (scale * major).min((room - 0.16) / 1.17);
            if span < 0.39 {
                continue;
            }
            let mut radius = span * 1.17 + 0.15;
            // Keep an entire bank clear of all reserved paths. Shorten
            // the colony before meshing if a school passes overhead.
            let free = |r: f32| {
                !border(p, r)
                    && !clearance::reserved(p, r)
                    && !schools.iter().any(|o| o.overlaps(p, r))
                    && !super::super::super::discoveries::bed_reserved(p, r)
            };
            if !free(radius) {
                span *= 0.49;
                radius = span * 1.17 + 0.15;
                if span < 0.40 || !free(radius) {
                    continue;
                }
            }
            if !terrain::safe(p + n * 0.346)
                || !clearance::resident_clear(p + n * 0.17, span * 0.59)
            {
                continue;
            }
            let horizon = Vec3::Y.cross(n).normalize();
            let turn =
                g.sym() * 0.163 - (0.155 * horizon.x + 0.18 * horizon.z) + (band - 0.5) * 0.244;
            let u = horizon * turn.cos() + n.cross(horizon) * turn.sin();
            let v = n.cross(u);
            // Related colonies share pigment over several metres. The
            // exposed upper edge pales from dark carmine to apricot.
            let zone = vnoise2(
                p.x * 0.17 + p.y * 0.21,
                p.z * 0.14 - p.x * 0.09,
                self.seed ^ 0x29a1,
            );
            let (base, edge, glow) = if ember {
                let x = ramp(0.23, 0.74, zone + g.sym() * 0.065);
                (
                    vec3(0.49, 0.053, 0.24).lerp(vec3(0.77, 0.19, 0.043), x),
                    vec3(1., 0.28, 0.42).lerp(vec3(1., 0.76, 0.18), x),
                    0.97,
                )
            } else {
                tint(
                    biome,
                    ((zone + g.sym() * 0.088).clamp(0., 0.99) * 3.) as usize,
                )
            };
            let f = Face {
                p,
                n,
                u,
                v,
                scale: span,
                base,
                edge,
                glow: glow * g.range(0.71, 1.07) * (1. + 0.14 * deep),
            };
            let fan = branching < 295
                && span > 0.79
                && g.chance(if ember { 0.73 } else { 0.42 + 0.16 * dim } + 0.16 * band);
            // Entrenched spurs break the long lines of the wave-cut
            // banks. They have a smaller plan area but greater relief.
            if fan
                && span > 1.03
                && n.y > -0.12
                && band > 0.28
                && g.chance(0.53)
                && !occupied.intersects(p + n * span * 0.26, span * 0.33)
            {
                let stone = if ember {
                    vec3(0.31, 0.15, 0.14)
                } else {
                    vec3(0.18, 0.26, 0.36)
                };
                let mut spur = f;
                // Reserve the uppermost branch at the end of the tallest
                // stack, including its laterally displaced shoulder.
                spur.scale = (span * 0.90).min(1.78 + 0.51 * reef);
                stack::grow(m, &spur, &mut g, biome, stone);
                occupied.mark(p + n * spur.scale * 0.21, spur.scale * 0.51);
                branching += 1;
                continue;
            }
            let root = sill(m, &f, &mut g, biome, band);
            if fan {
                branching += 1;
                // Draped colonies catch the current under a ledge, taking
                // over gradually from the upright fans lower in the canyon.
                let current = ramp(0.25, 0.77, zone + 0.19 * band);
                if g.chance((0.13 + 0.35 * dim + 0.34 * deep) * current) {
                    garland(m, &f, root, &mut g, deep);
                } else {
                    tree(m, &f, root, &mut g);
                }
            }
            occupied.mark(p, span * 0.36);
        }
    }
}

// A wave-cut shelf. Each section goes from the buried lower return past
// two eroded lips to the upper return. Offset the laminae vertically and
// horizontally so they erode at different rates on the same fault.
fn sill(m: &mut Mesh, f: &Face, g: &mut Rng, id: usize, band: f32) -> Vec3 {
    let q = f.scale;
    let phase = g.f32() * TAU;
    let width = g.range(0.56, 0.86);
    let height = g.range(0.137, 0.275);
    let lift = (q * g.range(0.122, 0.245)).min(0.50);
    let stone = match id {
        3 => vec3(0.243, 0.127, 0.113),
        5 => vec3(0.156, 0.189, 0.34),
        2 => vec3(0.19, 0.31, 0.24),
        _ => vec3(0.26, 0.31, 0.41),
    };
    let stages = if q > 2. {
        38
    } else if q > 1. {
        24
    } else {
        14
    };
    let mut root = f.p;
    let crust = g.chance(0.32 + 0.48 * band);
    let mut last = 0u32;
    let mut contact: Option<u32> = None;
    let slump = g.sym() * 0.073;
    for j in 0..=stages {
        let x = 2. * j as f32 / stages as f32 - 1.;
        let taper = (1. - x * x).max(0.).sqrt();
        let crest = (phase + x * 5.4).sin();
        let chip = (phase * 5. + 13. * x).cos();
        let fold = 0.84 + 0.084 * chip + 0.17 * crest;
        let cap = (phase * 1.7 + x * 8.6).sin();
        let crack = (phase * 3.7 + x * 6.4).cos().max(0.).powi(6);
        let center =
            f.p + q * (f.u * (width * x) + f.v * (0.051 * crest + 0.011 * chip + x * slump));
        let at = m.vtx.len() as u32;
        let mut lip = center;
        let mut toes = center;
        for k in 0..10 {
            let z = [-0.87, 0.13, 0.72, 0.83, 0.61, 0.46, 0.95, 1., 0.82, -0.81][k];
            let y = [
                -1., -0.82, -0.59, -0.41, -0.24, -0.18, 0.021, 0.26, 0.53, 0.94,
            ][k];
            let azimuth = [
                -1.39f32, -1.19, -0.75, 0.11, 0.68, -1.01, -0.74, 0.09, 0.78, 1.36,
            ][k];
            let lip_weight = if k > 4 {
                cap * 0.19 - 0.28 * crack
            } else {
                -cap * 0.13
            };
            let slope = 0.117 * (15. * x + phase - y * 0.17).sin() + 0.3 * x - 0.12 * chip;
            let normal = (f.n * azimuth.cos() + f.v * azimuth.sin() + f.u * slope).normalize();
            let p = center
                + f.v * (q * y * height * fold * taper)
                + f.n * (lift * z * (fold + lip_weight) * taper - 0.067 * (1. - taper));
            let mineral = [0.01, 0.12, 0.16, 0.35, 0.17, 0.08, 0.26, 0.41, 0.18, 0.082][k];
            let albedo = [0.34, 0.47, 0.79, 1., 0.63, 0.32, 0.65, 1., 1.11, 0.89][k];
            let pigment = mineral * (1. + 0.76 * crest);
            let c = stone.lerp(f.base, pigment) * albedo * (1. - 0.24 * crack);
            let i = m.v(p, normal, c, 1., albedo.min(1.));
            if j != 0 && k > 0 {
                m.quad(last + k as u32 - 1, i - 1, i, last + k as u32);
            }
            if k == 7 {
                lip = p;
            }
            if k == 3 {
                toes = p;
            }
        }
        if j == stages / 2 {
            root = lip;
        }
        // The swimmer collides with the actual stone lips. Avoid spheres
        // covering the whole surrounding water column of the soft fan.
        if lift > 0.136 && j % 2 == 1 {
            let r = (q * (2.02 * width / stages as f32)).clamp(0.059, 0.132);
            for p in [lip, toes] {
                if (p - f.p).dot(f.n) > 0.094 {
                    m.block(p - f.n * r * 0.53, r);
                }
            }
        }
        if crust {
            // The living mantle tapers into the corners of a fissure. Fold
            // the outer edge back around a beaded, scalloped growing tip.
            let wave = 0.5 + 0.5 * (phase * 3.85 + x * 16. + cap * 0.77).sin();
            let lit = (0.65 + 0.29 * cap - 0.54 * crack).clamp(0., 1.) * taper;
            let flap = lift * (0.56 + 0.38 * wave) * lit;
            let rise = 0.13 * chip + 0.11 * wave + 0.19 * cap;
            for k in 0..6 {
                let r = [-0.17, 0.42, 0.78, 1., 0.86, -0.12][k];
                let y = [-0.15, 0.05, 0.17, 0.29, 0.48, 0.39][k];
                let h = (y + rise * r) * flap;
                let offset = f.v * h + f.n * (r * flap - 0.014);
                let w = [0.12, 0.33, 0.56, 0.98, 0.64, 0.17][k];
                let norm = (f.v * [-0.84, -1., -0.79, 0.13, 0.95, 0.86][k]
                    + f.n * [0.54, 0.18, 0.37, 1., 0.33, -0.17][k]
                    + f.u * (0.26 * chip))
                    .normalize();
                polyp(
                    m,
                    lip + offset,
                    norm,
                    f.base.lerp(f.edge, w * w * (0.38 + 0.57 * lit)) * (0.53 + 0.46 * w),
                    w,
                    w * w * f.glow * lit,
                );
                m.motion([0., 0.75, 0., w * w * f.glow * lit]);
            }
            let next = at + 10;
            if let Some(start) = contact {
                for k in 0..5 {
                    m.quad(start + k, next + k, next + k + 1, start + k + 1);
                }
            }
            contact = Some(next);
            if flap > 0.097 && j % 2 == 1 {
                m.block(lip + f.n * flap * 0.57 + f.v * flap * 0.22, flap * 0.49);
            }
        }
        last = at;
    }
    m.soft_block(f.p + f.n * lift * 0.53, q * width + lift);
    root
}

// A hanging colony of coiling wire corals. A juvenile starts as a short
// open hook, while an older whip turns several times and carries paired
// rows of feeding polyps. The coil axis follows the local current. Left
// and right handed helices occur in the same colony.
fn garland(m: &mut Mesh, f: &Face, root: Vec3, g: &mut Rng, deep: f32) {
    let start = m.vtx.len();
    let count = if f.scale > 1.67 {
        3 + g.below(3)
    } else {
        2 + g.below(2)
    };
    let lean = g.sym() * 0.34;
    let height = f.scale * g.range(0.64, 0.86);
    let drift = if g.chance(0.18 + 0.31 * deep) {
        1.
    } else {
        -1.
    };
    for k in 0..count {
        let spread = k as f32 / (count - 1) as f32 * 2. - 1.;
        let angle = spread * g.range(0.35, 0.73) + lean;
        let along = f.v * angle.cos() * drift + f.u * angle.sin();
        let side = f.n.cross(along);
        let phase = g.f32() * TAU;
        let age = g.range(0.58, 1.) * (1. - spread.abs() * 0.16);
        let len = height * age;
        let turns = (g.range(0.92, 2.0) + deep * 0.88) * age;
        let pitch = turns * TAU * if g.chance(0.5) { -1. } else { 1. };
        let steps = (14.0 + turns * 8.).ceil() as usize;
        let width = g.range(0.052, 0.1);
        let direction = g.sym();
        let ink = f.base.lerp(f.edge, g.range(0.11, 0.36));
        let ivory = f.edge.lerp(vec3(1., 0.87, 0.68), g.range(0.15, 0.65));
        let center = |t: f32| {
            let ray = phase + t * pitch + 0.19 * (6.7 * t + phase).cos();
            let curl = 0.09 + 0.91 * ramp(0.04, 0.67, t);
            let envelope = width * curl * (0.64 + 0.35 * t + 0.13 * (5.3 * t + phase).sin());
            let arc = 0.098 * direction * t * t + ray.sin() * envelope;
            let bow = 0.222 * ramp(0., 0.46, t) + 0.062 * t + ray.cos() * envelope;
            root - f.n * 0.043 + len * (along * t + side * arc + f.n * bow)
        };
        let mut last = 0;
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let at = center(t);
            let axis = (center(t + 0.002) - center(t - 0.002)).normalize_or_zero();
            let u = axis.cross(f.n).normalize_or_zero();
            let v = u.cross(axis);
            let bud = ramp(0.91, 1., t);
            let width = len * (0.018 - 0.012 * t + 0.012 * bud);
            let blush = ramp(0.02, 0.74, t);
            let glow = (0.13 + 0.27 * blush + 0.49 * bud) * f.glow;
            let c = ink.lerp(ivory, 0.31 * blush + 0.47 * bud) * (0.58 + 0.5 * blush);
            let token = m.vtx.len() as u32;
            for h in 0..5 {
                let theta = h as f32 * TAU / 5.;
                let normal = u * theta.cos() + v * theta.sin();
                let ix = polyp(m, at + normal * width, normal, c, t, glow);
                let next = (h + 1) % 5;
                if j > 0 {
                    m.quad(last + h, last + next, token + next, ix);
                }
            }
            if j == steps {
                for h in 1..4 {
                    m.tri(token, token + h, token + h + 1);
                }
            } else if j > 2 {
                let pulse = g.range(0.57, 1.);
                let side = if j % 2 == 0 { u } else { -u };
                let reach = width * (1.65 + 2.3 * pulse * blush);
                let tip = at + (side + v * 0.41 + axis * 0.62) * reach;
                let offset = axis * width * 1.09;
                let color = ink.lerp(ivory, pulse);
                let n1 = (v + axis * 0.39).normalize_or_zero();
                let n2 = (v - axis * 0.39).normalize_or_zero();
                let a = polyp(m, tip + offset, n1, color, t, pulse * f.glow);
                let b = polyp(m, tip - offset, n2, color, t, pulse * f.glow);
                let d = polyp(m, tip + side * width * 1.65, side, ivory, t, pulse * f.glow);
                m.tri(token + 1, a, b);
                m.tri(a, b, d);
            }
            last = token;
        }
    }
    soft_tissue(m, start, root);
    m.soft_block(f.p, 1.17 * f.scale + 0.15);
}

// Low gorgonian fans grow up and across the stone. The growth angle
// inherited at each fork gives the crown large gaps and finer lace
// around its edges. The branch sections taper, then swell at the polyps.
pub(super) fn tree(m: &mut Mesh, f: &Face, root: Vec3, g: &mut Rng) {
    let lean = g.sym() * 0.49;
    let height = f.scale * g.range(0.72, 1.02);
    let depth = if height >= 1.42 { 5 } else { 4 };
    // Flare the base out into a dark mineral holdfast around the first
    // fork. The heel overlaps the lip, the throat cups the main stem.
    let stem = root - f.n * 0.019;
    let grip = m.vtx.len() as u32;
    for k in 0..3 {
        let center = root + f.n * [-0.048, 0.011, 0.041][k];
        let r = [0.083, 0.061, 0.028][k] * height;
        for h in 0..10 {
            let t = h as f32 * TAU / 10.;
            let d = f.u * t.cos() + f.v * t.sin();
            let n = (d + f.n * (k as f32 * 0.58)).normalize();
            let p = center + d * r * (1. + 0.21 * (4. * t + lean).cos());
            let i = polyp(m, p, n, f.base * (0.31 + 0.23 * k as f32), 0.21, 0.);
            if k > 0 {
                let next = grip + 10 * k as u32 + (h + 1) % 10;
                m.quad(i - 10, next - 10, next, i);
            }
        }
    }
    let arc = Arc {
        face: f,
        stem,
        height,
        lean,
        amber: f.edge.lerp(vec3(1., 0.88, 0.65), 0.29),
        twist: g.sym() * 0.51,
        depth,
    };
    arc.bough(m, g, Vec3::ZERO, lean, 0);
    // One soft bound for the reach of the whole fan. The branch work
    // stays against the wall, within the contact skin of the substrate.
    m.soft_block(f.p, 1.17 * f.scale + 0.15);
}

struct Arc<'a> {
    face: &'a Face,
    stem: Vec3,
    height: f32,
    lean: f32,
    amber: Vec3,
    twist: f32,
    depth: usize,
}
impl Arc<'_> {
    fn bough(&self, m: &mut Mesh, g: &mut Rng, from: Vec3, angle: f32, step: usize) {
        let f = self.face;
        let age = step as f32 / self.depth as f32;
        let final_pair = step == self.depth;
        let len =
            self.height * [0.143, 0.205, 0.181, 0.138, 0.108, 0.086][step] * g.range(0.84, 1.08);
        let turn = angle + g.sym() * 0.15;
        let dir = f.u * turn.sin() + f.v * turn.cos();
        let side = dir.cross(f.n);
        let reach = from + dir * len;
        let pos = |r: Vec3| {
            let dist = r.length() / self.height;
            let lift = (dist * 4.2).min(1.);
            self.stem
                + r
                + f.n * lift * (0.083 + self.twist * 0.059 * (r.dot(f.u) * 5.2 + dist * 3.6).sin())
        };
        let a = pos(from);
        let b = pos(reach);
        let shift = side * (0.14 * len * g.sym()) + f.n * (0.012 * g.sym());
        let mid = (a + b) * 0.5 + shift;
        let radius = self.height * [0.028, 0.021, 0.015, 0.010, 0.008, 0.0059][step];
        let flash = if final_pair { g.range(0.37, 1.) } else { 0. };
        let pale = f.edge.lerp(self.amber, flash);
        let col = f.base.lerp(pale, age * age * 0.48) * (0.77 + 0.32 * age);
        let roll = (f.n + side * (0.27 * turn.cos())).normalize();
        let transverse = dir.cross(roll);
        let first = m.vtx.len() as u32;
        for j in 0..3 {
            let center = [a, mid, b][j];
            let r = [1.15, 0.86, 0.73 + 0.79 * flash][j] * radius;
            let tip = if j == 2 { flash } else { 0. };
            let c = col.lerp(pale, tip);
            let shine = (0.13 + 0.37 * age * age + 0.47 * tip) * f.glow;
            for k in 0..4 {
                let x = if k == 0 || k == 3 { -1. } else { 1. };
                let y = if k < 2 { -1. } else { 1. };
                let n = (transverse * x + roll * y).normalize();
                let grain = if k < 2 { 0.61 } else { 1. };
                let i = polyp(
                    m,
                    center + n * r,
                    n,
                    c * grain,
                    0.31 + 0.58 * age,
                    shine * grain,
                );
                if j != 0 {
                    let next = first + j as u32 * 4 + (k + 1) % 4;
                    m.quad(i - 4, next - 4, next, i);
                }
            }
        }
        m.quad(first + 8, first + 9, first + 10, first + 11);
        if final_pair {
            // A pair of young lobes hangs just below each terminal bud.
            // They broaden the lace at distance, with staggered lengths
            // giving each fork a different silhouette.
            for hand in [-1., 1.] {
                let s = (age * 0.23 + flash * 0.67 + hand * 0.21).abs();
                let arm = radius * (2.31 + s * 4.15);
                let axis = (dir * (0.41 + s) + transverse * hand + roll * 0.27).normalize();
                let at = mid + axis * arm;
                let i = m.vtx.len() as u32;
                for sign in [-1., 1.] {
                    let curve = (roll + dir * sign).normalize();
                    polyp(
                        m,
                        at + curve * radius,
                        curve,
                        col.lerp(pale, 0.47),
                        0.83,
                        f.glow * 0.56,
                    );
                }
                polyp(m, at + axis * radius * 1.46, axis, pale, 1., f.glow * 0.83);
                let join = first + if hand > 0. { 6 } else { 7 };
                let join2 = first + if hand > 0. { 5 } else { 4 };
                m.quad(join, join2, i, i + 1);
                m.tri(i + 1, i, i + 2);
            }
            return;
        }
        let azimuth = turn * 0.74 + self.lean * 0.19;
        let spread = [0.68, 0.54, 0.42, 0.39, 0.31][step];
        for hand in [-1., 1.] {
            let angle = azimuth + hand * spread * g.range(0.64, 1.24);
            self.bough(m, g, reach, angle, step + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banks_stay_inside_their_reserved_radius_and_have_an_embedded_heel() {
        let mut g = Rng::new(89119);
        for k in 0..80 {
            let n = vec3(g.sym(), g.range(-0.42, 0.78), 0.71).normalize();
            let u = Vec3::Y.cross(n).normalize();
            let v = n.cross(u);
            let p = vec3(g.sym() * 1023., -52., g.sym() * 1023.);
            let (base, edge, glow) = tint(k % 7, k % 3);
            let f = Face {
                p,
                n,
                u,
                v,
                scale: g.range(0.79, 3.40),
                base,
                edge,
                glow,
            };
            let mut m = Mesh::default();
            let root = sill(&mut m, &f, &mut g, k % 7, 0.51);
            tree(&mut m, &f, root, &mut g);
            garland(&mut m, &f, root, &mut g, 0.85);
            let radius = 1.17 * f.scale + 0.15;
            assert!(m.idx.iter().all(|&x| (x as usize) < m.vtx.len()));
            assert!(m.vtx.iter().all(|a| {
                let r = Vec3::from(a.p) - p;
                r.length() < radius && Vec3::from(a.n).is_normalized()
            }));
            assert!(m.vtx.iter().any(|a| (Vec3::from(a.p) - p).dot(n) < -0.02));
            assert!(m
                .soft
                .iter()
                .chain(&m.blocks)
                .all(|&(s, r)| s.distance(p) + r <= radius));
        }
    }
}
