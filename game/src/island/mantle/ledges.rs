//! Limestone overhangs supporting encrusting colonies and feather stars.
//! Settlement uses area on the wet side of the actual face. The separate
//! reservoir avoids preferentially populating one end of a tall escarpment.
use super::*;
use std::collections::HashMap;
mod crests;
mod deep;
mod shallows;
mod stack;
mod walls;
mod wildlife;

struct Site {
    p: Vec3,
    n: Vec3,
    scale: f32,
    band: f32,
    key: u64,
}
pub(super) struct Garden {
    deep: deep::Nursery,
    wildlife: wildlife::Reef,
    walls: walls::Banks,
    strand: crests::Wrack,
    fringe: shallows::Fringe,
    seed: u64,
    rng: Rng,
    cells: Vec<Site>,
    clumps: Vec<Site>,
    recruits: Rng,
    offered: usize,
    seen: usize,
}

#[derive(Default)]
pub(super) struct Occupied(HashMap<[i32; 3], Vec<(Vec3, f32)>>);
impl Occupied {
    fn bins(p: Vec3, r: f32) -> impl Iterator<Item = [i32; 3]> {
        let lower = ((p - r) * 0.48).floor().as_ivec3();
        let upper = ((p + r) * 0.48).floor().as_ivec3();
        (lower.x..=upper.x).flat_map(move |x| {
            (lower.y..=upper.y).flat_map(move |y| (lower.z..=upper.z).map(move |z| [x, y, z]))
        })
    }
    pub(super) fn mark(&mut self, p: Vec3, r: f32) {
        for id in Self::bins(p, r) {
            self.0.entry(id).or_default().push((p, r));
        }
    }
    pub(super) fn intersects(&self, p: Vec3, r: f32) -> bool {
        Self::bins(p, r).any(|id| {
            self.0.get(&id).is_some_and(|group| {
                group
                    .iter()
                    .any(|&(q, reach)| p.distance_squared(q) < (r + reach).powi(2))
            })
        })
    }
}
impl Garden {
    pub(super) fn new(seed: u64, i: i32, j: i32) -> Self {
        let local = world::key(seed, NURSERY ^ 0x7c6670, i, j, 0);
        Self {
            deep: deep::Nursery::new(seed, local, i, j),
            wildlife: wildlife::Reef::new(seed, local, i, j),
            walls: walls::Banks::new(seed, local, i, j),
            strand: crests::Wrack::new(seed, local),
            fringe: shallows::Fringe::new(seed, local, i, j),
            seed,
            rng: Rng::new(local),
            cells: Vec::new(),
            clumps: Vec::new(),
            recruits: Rng::new(local ^ 0x6af74b),
            offered: 0,
            seen: 0,
        }
    }
    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        self.deep.sow([a, b, c], n, area);
        self.wildlife.sow([a, b, c], n, area);
        self.walls.sow([a, b, c], n, area);
        self.strand.sow([a, b, c], n, area);
        self.fringe.sow([a, b, c], n, area);
        if n.y < -0.65 {
            return;
        }
        if n.y > 0.75 {
            return;
        }
        let steep = ramp(0.89, 0.33, n.y);
        self.settle([a, b, c], n, area, steep);
        let rate = 0.094 + 0.39 * steep;
        let trials = (self.rng.f32() + area * rate).min(22.) as usize;
        for _ in 0..trials {
            let p = a.lerp(b.lerp(c, self.rng.f32()), self.rng.f32().sqrt());
            if !(-119.3..-1.12).contains(&p.y) {
                continue;
            }
            // The fractures dip with the current. Large outcrops occur in
            // connected bands. Juveniles at their margins stay near the rock.
            let warp = vnoise2(
                p.x * 0.12 + p.y * 0.08,
                p.z * 0.12 - p.y * 0.13,
                self.seed as u32 ^ 0x6891,
            );
            let breakline = vnoise2(
                p.x * 0.29 + p.z * 0.11 + p.y * 0.057 + warp,
                p.z * 0.24 - p.x * 0.12 + p.y * 0.51 + warp * 0.91,
                self.seed as u32 ^ 0xaf13,
            );
            let band = ramp(0.24, 0.74, warp * 0.32 + breakline * 0.68);
            if !self.rng.chance(0.081 + 0.88 * band) {
                continue;
            }
            let scale = ((0.32 + self.rng.f32().powf(1.48) * 1.21)
                * (0.5 + 0.86 * band)
                * (0.78 + steep * 0.36))
                .min(1.94)
                .min((-p.y - 0.6) * 0.88);
            if scale < 0.15 {
                continue;
            }
            self.seen += 1;
            let key = world::key(
                self.seed,
                NURSERY ^ 0x71f13,
                (p.x * 20.).round() as i32,
                (p.z * 20.).round() as i32,
                self.seen as u64,
            );
            let cell = Site {
                p,
                n,
                scale,
                band,
                key,
            };
            if self.cells.len() < 1130 {
                self.cells.push(cell);
            } else {
                let choice = self.rng.below(self.seen);
                if choice < self.cells.len() {
                    self.cells[choice] = cell;
                }
            }
        }
    }
    pub(super) fn grow(
        self,
        m: &mut Mesh,
        flora: &Mesh,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        if self.cells.is_empty()
            && self.clumps.is_empty()
            && self.deep.is_empty()
            && self.wildlife.sites.is_empty()
            && self.walls.is_empty()
            && self.strand.is_empty()
            && self.fringe.is_empty()
        {
            return;
        }
        let mut occupied = Occupied::default();
        for &(p, r) in flora
            .blocks
            .iter()
            .chain(&m.blocks)
            .chain(&flora.soft)
            .chain(&m.soft)
        {
            if r > 0.095 {
                occupied.mark(p, r);
            }
        }
        // The tall fans claim their reach first so later ledges and
        // crusts can settle in their shade without crossing the crown.
        // Reserve the footprint of the adult shallow clumps before
        // the scatter of small holdfasts consumes the remaining gaps.
        self.fringe.grow(m, &mut occupied, schools, &border);
        self.wildlife.grow(m, &mut occupied, schools, &border);
        self.deep.grow(m, &mut occupied, schools, &border);
        for s in self.cells {
            let Site {
                p,
                n,
                scale,
                band,
                key,
            } = s;
            let mut rng = Rng::new(key);
            let env = habitat::sample(p + n * 0.44);
            let field = ecology::grove(self.seed, p, n, &env);
            let (base, edge, light) = tint(
                env.dominant(),
                if rng.chance(0.83) {
                    field.tone
                } else {
                    rng.below(3)
                },
            );
            for span in [scale, scale * 0.46] {
                if span < 0.15 {
                    continue;
                }
                let center = p + n * span * 0.39;
                let radius = span * 0.96 + 0.079;
                if occupied.intersects(center, span * 0.54)
                    || !terrain::safe(p + n * (0.33 + span * 0.15))
                    || !clearance::resident_clear(center, span * 0.67)
                    || clearance::reserved(center, radius)
                    || border(center, radius)
                    || super::super::discoveries::bed_reserved(center, radius)
                    || schools.iter().any(|o| o.overlaps(center, radius))
                {
                    continue;
                }
                let horizon = if n.y.abs() < 0.96 {
                    Vec3::Y.cross(n).normalize()
                } else {
                    n.any_orthonormal_vector()
                };
                let turn = if n.y < 0.83 {
                    rng.sym() * 0.27
                } else {
                    field.flow + rng.sym() * 0.44
                };
                let u = horizon * turn.cos() + n.cross(horizon) * turn.sin();
                let v = n.cross(u);
                let f = Face {
                    p,
                    n,
                    u,
                    v,
                    scale: span,
                    base,
                    edge,
                    glow: light * field.glow * (0.57 + band * 0.51),
                };
                let at = m.vtx.len();
                let idx = m.idx.len();
                let hard = m.blocks.len();
                let soft = m.soft.len();
                shelf(m, &f, &mut rng, env.dominant(), band);
                let collides = m.blocks[hard..]
                    .iter()
                    .chain(&m.soft[soft..])
                    .any(|&(p, r)| {
                        schools.iter().any(|o| o.overlaps(p, r))
                            || border(p, r)
                            || clearance::reserved(p, r)
                    });
                if collides {
                    m.vtx.truncate(at);
                    m.idx.truncate(idx);
                    m.blocks.truncate(hard);
                    m.soft.truncate(soft);
                    continue;
                }
                occupied.mark(center, span * 0.48);
                break;
            }
        }
        for s in self.clumps {
            let radius = s.scale * 0.91 + 0.07;
            if occupied.intersects(s.p, s.scale * 0.29)
                || border(s.p, radius)
                || clearance::reserved(s.p, radius)
                || schools.iter().any(|o| o.overlaps(s.p, radius))
                || super::super::discoveries::bed_reserved(s.p, radius)
                || !terrain::safe(s.p + s.n * 0.33)
            {
                continue;
            }
            let id = habitat::sample(s.p + s.n * 0.34).dominant();
            crust_fan(m, &s, id);
            occupied.mark(s.p, s.scale * 0.185);
        }
        self.walls.grow(m, &mut occupied, schools, &border);
        self.strand.grow(m, &mut occupied, schools, border);
    }
}

// Rings run from the concealed keel to the colonised upper lip. All
// growth points are vertices of the rock just emitted, including on
// tilted and nearly vertical substrates. The mounds never use a height
// query that might inadvertently put them on a different side of a cave.
fn shelf(m: &mut Mesh, f: &Face, g: &mut Rng, biome: usize, band: f32) {
    let q = f.scale;
    let seed = g.f32() * TAU;
    let fingers = 3. + g.below(4) as f32;
    let stone = match biome {
        3 => vec3(0.32, 0.19, 0.14),
        5 => vec3(0.19, 0.22, 0.37),
        2 => vec3(0.29, 0.35, 0.22),
        1 => vec3(0.56, 0.49, 0.35),
        6 => vec3(0.48, 0.43, 0.33),
        _ => vec3(0.27, 0.32, 0.45),
    }
    .lerp(f.base, 0.17);
    // Dense beds develop deep undercuts. Keep a scattering of young
    // single outcrops in each stand where the old upper tiers have fallen.
    if q > 0.84 && f.n.y > -0.16 && g.chance(0.26 + 0.57 * band) {
        stack::grow(m, f, g, biome, stone);
        return;
    }
    let thick = g.range(0.116, 0.243);
    let width = g.range(0.39, 0.65);
    let reach = g.range(0.284, 0.415);
    let crown = g.range(-0.052, 0.09);
    let count = if q > 0.81 {
        24u32
    } else if q > 0.40 {
        16
    } else {
        12
    };
    let start = m.vtx.len() as u32;
    let mut ledge = f.p;
    let mut tip = f.p;
    for row in 0..7 {
        let radial = [0.33, 0.78, 0.89, 0.97, 1., 0.84, 0.38][row];
        let height = [-1., -0.73, -0.21, 0.17, 0.55, 0.84, 1.][row];
        let exposure = [0.28, 0.59, 0.76, 0.82, 1.03, 1., 0.85][row];
        for k in 0..count {
            let theta = k as f32 * TAU / count as f32;
            let (a, b) = theta.sin_cos();
            let seam = (theta * 2. + seed + 0.16 * height).cos();
            let lobe = (theta * fingers + seed).sin();
            let curl = (theta * 7. + seed * 3.).cos();
            let edge = radial * (1. + 0.132 * seam + 0.11 * lobe + 0.046 * curl);
            let shade = exposure * (1. + 0.08 * curl + 0.056 * seam);
            let normal = ((f.n * b + f.u * a * (reach / width)) * radial
                + f.v * [-1.42, -0.58, -0.17, 0.09, 0.33, 0.81, 1.39][row])
                .normalize();
            let axis = f.u * (a * edge * width) + f.n * (b * edge * reach + 0.043 + 0.079 * height);
            let pos = f.p
                + q * (axis
                    + f.v * (height * thick + crown * seam * radial + 0.027 * lobe + 0.014 * curl));
            let living = ramp(0.11, 0.91, b + 0.8 * seam - 0.37 * height);
            let c = stone.lerp(f.base, living * 0.58) * shade;
            let idx = m.v(pos, normal, c, 1., exposure.min(1.));
            if row > 0 {
                let next = start + row as u32 * count + (k + 1) % count;
                m.quad(idx - count, next - count, next, idx);
            }
            if row == 5 && k == 0 {
                tip = pos;
            }
            if row == 6 && k == count / 4 {
                ledge = pos;
            }
            if row == 3 && k % (count / 8).max(1) == 0 && b > -0.64 {
                m.block(pos - f.n * (0.036 * q), thick * q * 0.86);
            }
        }
    }
    for k in 1..count - 1 {
        m.tri(start, start + k + 1, start + k);
        let last = start + 6 * count;
        m.tri(last, last + k, last + k + 1);
    }
    m.block(f.p + f.n * q * 0.19, thick * q);
    // The living rim is a discontinuous band of cushion coral, pinched
    // back into the shoulder at both ends rather than hovering above it.
    if q > 0.46 && g.chance(0.32) {
        let offset = start + 4 * count;
        let run = (count / 3) as i32;
        for k in -run..=run {
            let ix = offset + (k + count as i32) as u32 % count;
            let pos = Vec3::from(m.vtx[ix as usize].p);
            let dir = Vec3::from(m.vtx[ix as usize].n);
            let shape = 1. - (k as f32 / run as f32).abs().powi(3);
            let w = q * (0.021 + 0.055 * shape * (1. + 0.21 * (k as f32 + seed).cos()));
            let prev = m.vtx.len() as u32;
            for row in 0..3 {
                let h = [-0.036, 0.37, -0.09][row];
                let t = [-0.41, 0., 0.61][row];
                let lift = [0.04, 0.91, 0.31][row];
                let p = pos + (dir * h + f.v * t) * w;
                polyp(
                    m,
                    p,
                    (dir + f.v * t).normalize(),
                    f.base.lerp(f.edge, shape * lift),
                    0.68 + 0.32 * lift,
                    f.glow * shape * 0.48 * lift,
                );
            }
            if k > -run {
                m.quad(prev - 3, prev - 2, prev + 1, prev);
                m.quad(prev - 2, prev - 1, prev + 2, prev + 1);
            }
        }
    }
    let upright = (f.n * 0.81 + f.v * 0.61 + Vec3::Y * 0.29).normalize_or_zero();
    let across = (f.u - upright * f.u.dot(upright)).normalize_or_zero();
    let f1 = Face {
        p: ledge,
        n: upright,
        u: across,
        v: upright.cross(across),
        scale: q * g.range(0.35, 0.66),
        base: f.base,
        edge: f.edge,
        glow: f.glow * 0.88,
    };
    if q > 0.38 && band > 0.18 {
        let roll = (g.f32() + [0.15, 0.61, 0.22, 0.87, 0.69, 0.46, 0.12][biome]).fract();
        if roll < 0.22 && biome != 2 {
            let mut tube = f1;
            tube.scale = tube.scale.min(0.58);
            tube.chimneys(m, g);
        } else if roll < 0.50 {
            f1.rosette(m, g, true);
        } else {
            f1.fronds(m, g, q > 0.93);
        }
    }
    let normal = (f.n + f.v * 0.28).normalize();
    let tufts = Face {
        p: tip,
        n: normal,
        u: f.u,
        v: normal.cross(f.u),
        scale: q * g.range(0.13, 0.29),
        base: f.base.lerp(stone, 0.23),
        edge: f.edge,
        glow: f.glow * 0.77,
    };
    blades(m, tufts, Rng::new(g.next_u64()));
}

// Thin encrusting colonies occupy more area than upright corals but have
// very little reach. Their seed stream and spacing are independent of the
// large colonies. A full-height face retains its own runs of young growth.
impl Garden {
    fn settle(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32, steep: f32) {
        let attempts = (area * (0.37 + 2.15 * steep) + self.recruits.f32()).min(60.) as usize;
        for _ in 0..attempts {
            let p = a.lerp(b.lerp(c, self.recruits.f32()), self.recruits.f32().sqrt());
            if !(-119.65..-1.22).contains(&p.y) {
                continue;
            }
            let drift = vnoise2(
                p.x * 0.16 + p.y * 0.19,
                p.z * 0.11 + p.x * 0.08 - p.y * 0.22,
                self.seed as u32 ^ 0xcb51,
            );
            let shelter = vnoise2(
                p.x * 0.41 + p.z * 0.29 + 1.87 * drift,
                p.y * 0.56 + p.z * 0.31 - p.x * 0.15 + drift * 0.59,
                self.seed as u32 ^ 0x8f21,
            );
            let band = ramp(0.27, 0.67, 0.73 * shelter + 0.27 * drift);
            if !self.recruits.chance(0.113 + 0.81 * band) {
                continue;
            }
            let scale =
                ((0.43 + 0.83 * self.recruits.f32().powf(1.21)) * (0.47 + 0.66 * band)).min(1.12);
            self.offered += 1;
            let key = self.recruits.next_u64();
            let site = Site {
                p,
                n,
                scale,
                band,
                key,
            };
            if self.clumps.len() < 2112 {
                self.clumps.push(site);
            } else {
                let k = self.recruits.below(self.offered);
                if k < self.clumps.len() {
                    self.clumps[k] = site;
                }
            }
        }
    }
}

// A low, asymmetric scroll grows from a single buried heel. The top is
// closed across its entire centre. The skirt rolls over and folds into
// the heel below, leaving room for young leaves above older ones.
fn crust_fan(m: &mut Mesh, site: &Site, id: usize) {
    let mut g = Rng::new(site.key);
    let (base, edge, light) = tint(
        id,
        if g.chance(0.78) {
            (site.band * 2.96) as usize
        } else {
            g.below(3)
        },
    );
    let n = site.n;
    let p = site.p;
    let u = Vec3::Y.cross(n).normalize();
    let v = n.cross(u);
    let size = site.scale;
    let primary = g.f32() * TAU;
    let size_bias = g.range(0.82, 1.04);
    let recruits = if size > 0.68 && site.band > 0.5 {
        if g.chance(0.32) {
            2
        } else {
            1
        }
    } else if size > 0.46 && g.chance(0.41) {
        1
    } else {
        0
    };
    let whorl = g.range(1.24, 2.67) * if g.chance(0.5) { 1. } else { -1. };
    let heel = p - n * (0.04 + 0.03 * size);
    let tone = g.range(0.62, 0.91);
    for layer in 0..=recruits {
        let k = layer as f32;
        let q = size * (1. - 0.253 * k);
        let angle = primary + whorl * k;
        let flow = u * angle.cos() + v * angle.sin();
        let stretch = g.range(0.52, 0.91);
        let crest = g.range(0.049, 0.116);
        let phase = g.f32() * TAU;
        let lobes = 3. + g.below(4) as f32;
        let hue = base.lerp(edge, g.range(0.04, 0.19)) * tone;
        let paint = hue.lerp(edge, g.range(0.26, 0.68));
        let bright = light * site.band * g.range(0.19, 0.48);
        let count = if q > 0.84 {
            24u32
        } else if q > 0.47 {
            18
        } else {
            13
        };
        let collar = size * (0.063 + 0.076 * k);
        let center = p + n * collar + flow * q * (0.055 + 0.065 * k);
        let under = polyp(m, heel, -n, hue * 0.25, 0.04, 0.);
        let top = polyp(m, center, n, hue * 0.69, 0.51, 0.);
        let first = m.vtx.len() as u32;
        for j in 0..count {
            let a = j as f32 * TAU / count as f32;
            let (y, x) = a.sin_cos();
            let side = n.cross(flow);
            let ray = flow * x + side * y * stretch;
            let radial = ray.normalize();
            let tangent = n.cross(radial);
            let fold = (a * lobes + phase).sin();
            let frill = (a * (lobes + 3.) - phase).cos();
            let spread = 0.29 + 0.215 * x + 0.037 * fold + 0.013 * frill;
            let extent = q * size_bias * spread;
            let height = q * (crest + x * 0.046 + 0.043 * fold + 0.014 * frill);
            let roll = q * (0.061 + 0.02 * fold);
            for r in 0..5 {
                let t = [0.42, 0.79, 0.96, 1., 0.91][r];
                let curl = [0.11, 0.58, 1., 0.79, -0.07][r];
                let h = (height * t + curl * roll) - if r == 4 { 0.048 * q } else { 0. };
                let pos = center + ray * (extent * t) + n * h;
                let normal = (n * [1., 0.93, 0.88, 0.15, -0.74][r]
                    + radial * [-0.14, -0.41, -0.19, 0.92, 0.51][r]
                    - tangent * (0.29 * t * (a * lobes + phase).cos()))
                .normalize();
                let rib = 0.89 + 0.09 * fold + 0.05 * frill;
                let ink = hue.lerp(paint, [0.08, 0.26, 0.83, 1., 0.14][r])
                    * rib
                    * [0.91, 1., 1.06, 0.97, 0.57][r];
                let rim = bright * [0.02, 0.08, 0.58, 1., 0.05][r] * (0.74 + 0.26 * fold);
                let i = polyp(m, pos, normal, ink, [0.68, 0.79, 0.94, 1., 0.43][r], rim);
                let nxt = first + 5 * ((j + 1) % count) + r as u32;
                if r == 0 {
                    m.tri(top, i, nxt);
                } else {
                    m.quad(i - 1, i, nxt, nxt - 1);
                }
                if r == 4 {
                    m.tri(under, nxt, i);
                }
                if r == 2 && j % 3 == 1 && h + collar > 0.097 {
                    m.block(pos - n * 0.036, q * 0.053);
                }
            }
        }
        if collar > 0.11 {
            m.block(center - n * 0.04, 0.069 * q);
        }
        for v in &mut m.vtx[under as usize..] {
            v.motion[1] = 0.75;
        }
    }
}
