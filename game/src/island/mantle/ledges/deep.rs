//! Mature deep-water corals. Large colonies prefer a broken contour of
//! hard rock. A separate random stream means extending a colony does not
//! move the lower layers or change its neighbours' growth plans.
use super::*;
use crate::island::discoveries;

pub(super) struct Nursery {
    seed: u64,
    center: Vec3,
    g: Rng,
    sites: Vec<Site>,
    offered: usize,
}

impl Nursery {
    pub(super) fn new(seed: u64, local: u64, i: i32, j: i32) -> Self {
        Self {
            seed,
            center: vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.),
            g: Rng::new(local ^ 0x65_7069_7068_7974),
            sites: Vec::new(),
            offered: 0,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.sites.is_empty()
    }

    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        if n.y < -0.21 || a.y.min(b.y).min(c.y) > -9. {
            return;
        }
        let trials = (area * 0.137 + self.g.f32()).min(9.) as usize;
        for _ in 0..trials {
            let p = a.lerp(b.lerp(c, self.g.f32()), self.g.f32().sqrt());
            // Break up interior banks where light still reaches large colonies.
            // On sand, wave action and light favour the shorter beds.
            let ridge =
                (1. - ramp(0.48, 0.98, n.y)) * (1. - ramp(833., 963., p.x.abs().max(p.z.abs())));
            let deep = ramp(26., 52., -p.y).max(ramp(9., 28., -p.y) * ridge * 0.90);
            if deep <= 0. {
                continue;
            }
            // Offset runs of colonies with a long fault, including on
            // nearly vertical faces. The clefts between remain unplanted.
            let flow = 0.78 * p.x + 0.62 * p.z + 0.36 * p.y;
            let across = 0.62 * p.x - 0.78 * p.z + 0.74 * p.y;
            let warp = vnoise2(flow * 0.062, across * 0.046, self.seed as u32 ^ 0x7eae);
            let seam = vnoise2(
                flow * 0.084 + warp,
                across * 0.156 + 1.43 * warp,
                self.seed as u32 ^ 0x39e4,
            );
            let band = ramp(0.34, 0.76, 0.67 * seam + 0.33 * warp);
            if !self.g.chance(deep * (0.085 + 0.91 * band)) {
                continue;
            }
            let scale = (1.95 + 3.53 * self.g.f32().powf(1.23))
                * (0.63 + 0.37 * band)
                * (0.65 + 0.35 * deep);
            if scale < 1.6 {
                continue;
            }
            let site = Site {
                p,
                n,
                scale,
                band,
                key: self.g.next_u64(),
            };
            self.offered += 1;
            if self.sites.len() < 384 {
                self.sites.push(site)
            } else {
                let k = self.g.below(self.offered);
                if k < self.sites.len() {
                    self.sites[k] = site;
                }
            }
        }
    }

    pub(super) fn grow(
        mut self,
        m: &mut Mesh,
        occupied: &mut Occupied,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        // Older colonies claim the exposed ridges first. Prioritise
        // height with some jitter, rather than the order of mesh faces.
        let weight = |s: &Site| s.scale + 2.35 * (s.key as u16 as f32 / 65535.);
        self.sites
            .sort_unstable_by(|a, b| weight(b).total_cmp(&weight(a)));
        let mut centers = Vec::<(Vec3, f32)>::new();
        let trace = std::env::var_os("MOONVEIL_COLONY_LOG").is_some();
        let start = m.vtx.len();
        let clear = |p: Vec3, r: f32| {
            let d = p - self.center;
            d.x.abs().max(d.z.abs()) + r < 31.93
                && !schools.iter().any(|o| o.overlaps(p, r + 0.09))
                && !border(p, r + 0.09)
                && !clearance::reserved(p, r + 0.09)
                && !discoveries::bed_reserved(p, r + 0.08)
        };
        for Site {
            p,
            n,
            scale,
            band,
            key,
        } in self.sites
        {
            if centers.len() >= 48 || m.vtx.len() - start > 99000 {
                break;
            }
            if centers
                .iter()
                .any(|&(q, r)| p.distance_squared(q) < (r + 0.55 * scale).powi(2))
                || occupied.intersects(p + n * 0.22, 0.155)
                || !clear(p, 0.36)
                || !terrain::safe(p + n * 0.39)
            {
                continue;
            }
            let env = habitat::sample(p + n * 0.44);
            if env.weights[4] > 0.18 {
                let region = crate::island::pacific::sample(self.seed, p);
                let open = region.sand.max(region.tower * 0.89).max(region.drop * 0.71);
                if (key >> 32) as u16 as f32 / 65535. < ramp(0.14, 0.74, open) {
                    continue;
                }
            }
            let grove = ecology::grove(self.seed, p, n, &env);
            let mut g = Rng::new(key);
            if !g.chance(0.48 + 0.35 * grove.age + 0.17 * grove.canopy) {
                continue;
            }
            let fan = grove.family + 0.34 * g.sym() < 0.39 + 0.33 * (1. - n.y);
            // Use the direction of flow on horizontal beds, and extend
            // along the wall on a scarp. Both forms lean up into the water.
            let across = if n.y > 0.95 {
                n.any_orthonormal_vector()
            } else {
                Vec3::Y.cross(n).normalize()
            };
            let turn = grove.flow * ramp(0.45, 0.98, n.y) + 0.28 * g.sym();
            let u = across * turn.cos() + n.cross(across) * turn.sin();
            let tilt = g.range(0.69, 1.15) * ramp(0.98, 0.19, n.y);
            let up = (n * tilt.cos() + n.cross(u) * tilt.sin()).normalize();
            let (base, edge, light) = tint(env.dominant(), grove.tone);
            let edge = edge.lerp(
                if fan {
                    vec3(1., 0.69, 0.49)
                } else {
                    vec3(0.33, 0.98, 0.92)
                },
                g.range(0.07, 0.31),
            );
            // Check the approach cheaply before meshing. Each finished
            // wing or leaf gets a separate volume so schools can pass
            // close above and behind the lace.
            for q in [scale, scale * 0.64] {
                if q < 1.58 {
                    continue;
                }
                let crown = p + up * (q * 0.66);
                if !terrain::safe(crown)
                    || !terrain::safe(p + up * (q * 0.95))
                    || !clear(crown, q * 0.24)
                    || !clearance::resident_clear(crown, q * 0.42)
                    || occupied.intersects(crown, q * 0.33)
                    || occupied.intersects(p + up * (q * 0.34), q * 0.16)
                {
                    continue;
                }
                let f = Face {
                    p,
                    n: up,
                    u,
                    v: up.cross(u),
                    scale: q,
                    base,
                    edge,
                    glow: light * (0.64 + 0.27 * grove.glow + 0.13 * band),
                };
                let at = m.vtx.len();
                let ix = m.idx.len();
                let solid = m.blocks.len();
                let soft = m.soft.len();
                let mut tissue = g.clone();
                grow(m, &f, n, fan, &mut tissue);
                let clipping = m.soft[soft..]
                    .iter()
                    .any(|&(p, r)| !clear(p, r) || !clearance::resident_clear(p, r * 0.74))
                    || m.blocks[solid..].iter().any(|&(p, r)| !clear(p, r));
                if clipping {
                    m.vtx.truncate(at);
                    m.idx.truncate(ix);
                    m.blocks.truncate(solid);
                    m.soft.truncate(soft);
                    continue;
                }
                if trace {
                    eprintln!(
                        "Colony {} {} {} {} {}",
                        p.x,
                        p.y,
                        p.z,
                        q,
                        if fan { "fan" } else { "spiral" }
                    );
                }
                centers.push((p, q * 0.64));
                for &(p, r) in &m.soft[soft..] {
                    occupied.mark(p, r * 0.72);
                }
                break;
            }
        }
    }
}

// A fluted foot grows from below the triangle into the stem. Only the
// mineralised base and stem are rigid. The mesh above yields to swimmers.
fn grow(m: &mut Mesh, f: &Face, normal: Vec3, fan: bool, g: &mut Rng) {
    let stem = f.scale * if fan { 0.117 } else { 0.57 };
    let end = f.p + f.n * stem;
    let start = m.vtx.len() as u32;
    let anchor = f.p - normal * 0.14;
    let base = f.scale * if fan { 0.055 } else { 0.063 };
    for k in 0..6 {
        let t = [0., 0.08, 0.21, 0.39, 0.76, 1.][k];
        let p = anchor.lerp(end, t);
        let r = base * [1.22, 1.26, 0.88, 0.67, 0.48, 0.39][k];
        for j in 0..12 {
            let a = TAU * j as f32 / 12.;
            let d = f.u * a.cos() + f.v * a.sin();
            let flute = (a * 5. + t * 3.).cos();
            let shade = 0.45 + 0.39 * t + 0.098 * flute;
            let n = (d + f.n * 0.17).normalize();
            let v = polyp(
                m,
                p + d * r * (1. + 0.17 * flute),
                n,
                f.base * shade,
                t * 0.59,
                0.13 * t,
            );
            if k > 0 {
                let next = start + 12 * k as u32 + (j + 1) % 12;
                m.quad(v - 12, next - 12, next, v);
            }
        }
    }
    let steps = (stem / 0.15).ceil() as usize;
    for k in 0..=steps {
        let t = k as f32 / steps as f32;
        m.block(f.p.lerp(end, t), base * (1. - 0.54 * t));
    }
    m.soft_block(f.p.lerp(end, 0.5), stem * 0.5 + base * 1.65 + 0.15);
    if fan {
        lace(m, f, end, g)
    } else {
        scrolls(m, f, anchor, end, g)
    }
}

// Enclose emitted sections, including lateral curvature, instead of
// extrapolating a radius from an unbent branch. Soft coral motion has a
// further ~3 cm of sway in open water.
fn envelope(m: &mut Mesh, start: usize) {
    let vertices = &m.vtx[start..];
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for v in vertices {
        let p = Vec3::from(v.p);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let center = 0.5 * (lo + hi);
    let radius = vertices
        .iter()
        .map(|v| Vec3::from(v.p).distance_squared(center))
        .fold(0f32, f32::max)
        .sqrt();
    m.soft_block(center, radius + 0.054);
}

// A broad fenestrated gorgonian. Each curved rib forks, then fuses
// with the previous rib at irregular intervals. Farther up, the spaces
// between the branches open out and end in asymmetric polyp clusters.
fn lace(m: &mut Mesh, f: &Face, stem: Vec3, g: &mut Rng) {
    let ribs = if f.scale < 2.75 { 15 } else { 21 };
    let q = f.scale * 0.86;
    let yaw = g.sym() * 0.19;
    let angle = g.range(0.81, 1.32);
    let curl = g.range(0.073, 0.29) * if g.chance(0.5) { 1. } else { -1. };
    let phase = g.range(0., TAU);
    let blush = f.edge.lerp(vec3(1., 0.75, 0.48), g.range(0.19, 0.72));
    let mut last = [Vec3::ZERO; 11];
    let mut section = m.vtx.len();
    for j in 0..ribs {
        let side = 2. * j as f32 / (ribs - 1) as f32 - 1.;
        let theta = side * angle + yaw;
        let split = (3.7 * side + phase).sin();
        let reach =
            q * (0.90 + 0.061 * split + 0.076 * (11. * side + phase).cos() + 0.046 * g.sym());
        let width = q * (0.0072 + g.f32() * 0.0049);
        let hue = f.base.lerp(f.edge, (0.067 + 0.059 * split).max(0.));
        let mut path = [Vec3::ZERO; 11];
        let zone = 0.19 * (phase + side * 2.67).cos();
        for (k, p) in path.iter_mut().enumerate() {
            let t = k as f32 / 10.;
            let a = theta * (0.55 + 0.45 * t) + 0.027 * g.sym() + 0.11 * split * (1. - t);
            let rise = t * reach;
            let drift = t * curl * (0.5 * (phase + side * 4.2 + t * 1.8).sin() + 0.86 * side);
            *p = stem + rise * (f.u * a.sin() + f.n * a.cos() + f.v * (drift + 0.018 * g.sym()));
        }
        // Crossbars and sprays sit between rib rings in the vertex
        // stream, so retain the previous ring's address explicitly.
        let mut previous = m.vtx.len() as u32;
        for (k, &p) in path.iter().enumerate() {
            let t = k as f32 / 10.;
            let dir = (path[(k + 1).min(10)] - path[k.saturating_sub(1)]).normalize();
            let cross = dir.cross(f.v).normalize();
            let ortho = cross.cross(dir);
            let flare = ramp(0.81, 1., t);
            let r = width * (1.44 - 1.11 * t + 0.54 * flare);
            let limb = hue
                .lerp(f.edge, 0.13 * t + 0.54 * t.powi(3))
                .lerp(blush, flare * 0.81);
            let w = t * (0.36 + 0.28 * t) + 0.32 * flare;
            let power = f.glow * (0.082 + 0.29 * t + 0.37 * flare);
            let ring = m.vtx.len() as u32;
            for l in 0..5 {
                let az = TAU * l as f32 / 5.;
                let n = cross * az.cos() + ortho * az.sin();
                let v = polyp(m, p + n * r, n, limb * (0.87 + 0.17 * az.sin()), w, power);
                if k != 0 {
                    let next = (l + 1) % 5;
                    m.quad(previous + l, previous + next, ring + next, v);
                }
            }
            previous = ring;
            if k == 10 {
                for l in 1..4 {
                    m.tri(ring, ring + l, ring + l + 1);
                }
            }
            // Fine transverse ribs leave torn openings toward the
            // margin. Each darkened lower edge curls into the light.
            if j != 0 && k >= 3 && g.chance(0.84 - 0.44 * t + zone * 0.24) {
                let from = path[k - 1].lerp(p, g.range(0.01, 0.59));
                let to = last[k].lerp(last[k - 1], g.range(0.07, 0.48));
                let mid = (from + to) * 0.5
                    + dir * (q * g.range(0.006, 0.038))
                    + ortho * (q * 0.013 * g.sym());
                for (row, center) in [from, mid, to].into_iter().enumerate() {
                    for l in 0..3 {
                        let d = dir * (l as f32 - 1.) + ortho * [0., 0.55, 0.][l];
                        let n = (ortho + dir * (l as f32 - 1.)).normalize();
                        let pigment = limb.lerp(blush, 0.16 * t) * [0.71, 0.93, 1.12][l];
                        let i = polyp(
                            m,
                            center + d * (0.78 * r),
                            n,
                            pigment,
                            w * 0.77,
                            power * [0.47, 0.62, 0.97][l],
                        );
                        if row != 0 && l != 0 {
                            m.quad(i - 4, i - 3, i, i - 1);
                        }
                    }
                }
            }
            // At the ends of each rib, tapered flowerlets and swollen
            // nodes remain individually visible against the open water.
            if k >= 6 && g.chance(0.69 + 0.31 * flare) {
                for sign in [-1., 1.] {
                    let length = q * g.range(0.031, 0.101) * (0.69 + 0.4 * t);
                    let branch = (dir * g.range(0.3, 1.4) + cross * sign + ortho * g.sym() * 0.61)
                        .normalize();
                    let tangent = branch.cross(ortho).normalize();
                    let hot = limb.lerp(blush, g.range(0.38, 0.93));
                    let strength = f.glow * g.range(0.39, 0.78);
                    for row in 0..4 {
                        let b = [0., 0.61, 0.83, 1.][row];
                        let node = p + branch * (b * length) + ortho * (b * b * length * 0.24);
                        let wide = width * [0.41, 0.57, 1.02, 0.055][row];
                        for l in 0..4 {
                            let n = [tangent, ortho, -tangent, -ortho][l as usize];
                            let i = polyp(
                                m,
                                node + n * wide,
                                n,
                                limb.lerp(hot, b),
                                t * 0.51 + b * 0.46,
                                strength * (0.18 + 0.82 * b),
                            );
                            if row > 0 {
                                let next = if l == 3 { i - 3 } else { i + 1 };
                                m.quad(i - 4, next - 4, next, i);
                            }
                        }
                    }
                }
            }
        }
        last = path;
        if (j + 1) % (ribs / 3) == 0 {
            envelope(m, section);
            soft_tissue(m, section, stem);
            section = m.vtx.len();
        }
    }
}

// Folded foliose growth winds around one skeleton. Old leaves spread
// sideways. Young leaves curl around a steep fluted throat at the crown.
// Each lip folds down into a darker under-surface all the way to the stem.
fn scrolls(m: &mut Mesh, f: &Face, start: Vec3, end: Vec3, g: &mut Rng) {
    let phase = g.range(0., TAU);
    let leaves = 4 + g.below(4);
    let whorl = g.range(1.82, 2.78) * if g.chance(0.5) { 1. } else { -1. };
    let broad = g.range(0.84, 1.18);
    let skirt = g.range(0.68, 1.14);
    for k in 0..leaves {
        let last = k == leaves - 1;
        let juvenile = k as f32 / (leaves - 1) as f32;
        let angle = phase + whorl * k as f32 + 0.19 * g.sym();
        let radial = f.u * angle.cos() + f.v * angle.sin();
        let u = f.n.cross(radial);
        let along = 0.27 + 0.73 * juvenile;
        let heel = start.lerp(end, along);
        let q = f.scale * g.range(0.84, 1.07);
        let tilt = if last {
            0.27
        } else {
            0.87 - 0.35 * juvenile + 0.11 * g.sym()
        };
        let axis = f.n * tilt.cos() + radial * tilt.sin();
        let v = axis.cross(u);
        let height = q * if last { 0.41 } else { 0.29 + 0.047 * juvenile };
        let radius = q * if last {
            0.24 * skirt
        } else {
            (0.33 - 0.104 * juvenile) * broad
        };
        let ripple = g.range(0., TAU);
        let lobes = (5 + g.below(4)) as f32;
        let fins = if q < 2.3 { 32 } else { 44 };
        let hue = f.base.lerp(f.edge, 0.12 * juvenile) * g.range(0.75, 1.01);
        let tip = f.edge.lerp(vec3(1., 0.75, 0.63), g.range(0., 0.35));
        let brightness = f.glow * (0.58 + 0.19 * juvenile);
        let first = m.vtx.len() as u32;
        // The inner surface rises through a recessed groove, curls
        // over a narrow bright hem, then returns down the ridged belly.
        for j in 0..fins {
            let a = TAU * j as f32 / fins as f32;
            let dir = u * a.cos() + v * a.sin();
            let around = axis.cross(dir);
            let wave = (lobes * a + ripple).sin();
            let low = (a * 3. - ripple).cos();
            let corrugation = (a * (lobes + 5.) + ripple * 2.).sin();
            let spread = 0.87 + 0.084 * low + 0.057 * wave + 0.034 * corrugation + 0.19 * a.sin();
            let fold = 0.123 * wave + 0.09 * low + 0.043 * corrugation;
            let spill = 0.64 + 0.16 * wave + 0.19 * low;
            let seam = 0.72 + 0.28 * (ripple * 3. + a * 17.).cos();
            for row in 0..11 {
                let t = [
                    0.036, 0.18, 0.38, 0.65, 0.87, 0.96, 1., 0.98, 0.86, 0.49, 0.09,
                ][row];
                let h = [
                    0.018, 0.29, 0.61, 0.74, 0.86, 0.96, 1., 0.91, 0.76, 0.55, -0.027,
                ][row];
                let inner = [
                    0.97, 0.46, 0.57, 0.86, 0.63, 0.67, 0.86, 0.18, -0.91, -0.68, -0.41,
                ][row];
                let rib = [
                    -0.12, -1., -0.76, -0.29, -0.52, -0.63, 0.28, 1., 0.53, 0.59, 1.,
                ][row];
                let age = [
                    0.014, 0.26, 0.45, 0.61, 0.72, 0.86, 1., 0.87, 0.52, 0.27, 0.13,
                ][row];
                let shine = [
                    0.01, 0.064, 0.13, 0.18, 0.21, 0.42, 1., 0.49, 0.27, 0.21, 0.04,
                ][row];
                let ring = spread * t + 0.019 * wave * (1. - t) * age;
                let p = heel
                    + axis * height * (h + t * t * fold)
                    + dir * (radius * ring)
                    + radial * (q * 0.091 * h * h);
                let n = (dir * ring * 0.07 + axis * inner + dir * rib
                    - around * (age * (lobes * a + ripple).cos() * 0.39))
                    .normalize();
                let color = hue.lerp(tip, shine * spill)
                    * (0.43 + 0.58 * age + 0.14 * corrugation + 0.12 * low);
                let w = brightness * shine * (0.49 + 0.51 * seam) * (0.75 + 0.25 * spill);
                let i = polyp(m, p, n, color, age, w);
                m.motion([0., 0.75, 0., w]);
                let next = first + 11 * ((j + 1) % fins) + row as u32;
                if row > 0 {
                    m.quad(i - 1, i, next, next - 1);
                }
                // Keep the hard shell thin so water between leaves is
                // usable. Match the number of contacts to the rim width.
                if row == 6 || (row == 3 && j % 2 == 0) || (row == 1 && j % 5 == 0) {
                    let r = if row == 1 { 0.122 } else { 0.097 };
                    m.block(p - axis * 0.034, (radius * r).clamp(0.045, 0.142));
                }
            }
        }
        for j in 1..fins - 1 {
            m.tri(first, first + 11 * j, first + 11 * (j + 1));
            m.tri(first + 10, first + 11 * (j + 1) + 10, first + 11 * j + 10);
        }
        envelope(m, first as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mature_growth_stays_rooted_and_within_its_reserved_volumes() {
        let mut g = Rng::new(408556);
        for i in 0..48 {
            let n = vec3(g.sym(), g.range(-0.14, 1.), 0.68).normalize();
            let u = Vec3::Y.cross(n).normalize();
            let tilt = g.range(0.25, 1.16);
            let up = n * tilt.cos() + n.cross(u) * tilt.sin();
            let (base, edge, glow) = tint(i % 7, i % 3);
            let f = Face {
                p: vec3(g.sym() * 1000., -72., g.sym() * 1000.),
                n: up,
                u,
                v: up.cross(u),
                scale: g.range(1.58, 5.48),
                base,
                edge,
                glow,
            };
            let mut m = Mesh::default();
            grow(&mut m, &f, n, i % 2 == 0, &mut g);
            // The maximum fan has 21 ribs, 8 crossbars and 10 sprays
            // per rib, plus the 72 vertices in the shared holdfast.
            assert!((900..=72 + 21 * (55 + 8 * 9 + 10 * 16)).contains(&m.vtx.len()));
            assert!(m.idx.iter().all(|&j| (j as usize) < m.vtx.len()));
            // A stale rib index after a fork stretches a long triangle
            // back to an earlier ring and fills in the openings.
            let limit = if i % 2 == 0 { 0.19 } else { 0.37 } * f.scale;
            for tri in m.idx.chunks_exact(3) {
                let at = |k: usize| Vec3::from(m.vtx[tri[k] as usize].p);
                assert!((0..3).all(|k| at(k).distance(at((k + 1) % 3)) < limit));
            }
            assert!(m.vtx.iter().any(|v| (Vec3::from(v.p) - f.p).dot(n) < -0.03));
            assert!(m
                .vtx
                .iter()
                .any(|v| (Vec3::from(v.p) - f.p).dot(up) > 0.66 * f.scale));
            for v in &m.vtx {
                let p = Vec3::from(v.p);
                assert!(p.is_finite() && Vec3::from(v.n).is_normalized());
                assert!(m.soft.iter().any(|&(s, r)| s.distance(p) <= r));
            }
            assert!(m
                .blocks
                .iter()
                .all(|&(p, r)| (0.03..0.5).contains(&r) && p.is_finite()));
        }
    }

    #[test]
    fn no_deep_colonies_on_the_shallow_reef() {
        let mut a = Nursery::new(2056, 124, 0, 0);
        for _ in 0..200 {
            a.sow(
                [vec3(1., -12., 1.), vec3(1., -19., 2.), vec3(3., -23., 2.)],
                Vec3::Y,
                14.,
            );
        }
        assert!(a.is_empty());
    }
}
