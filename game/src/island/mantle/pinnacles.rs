//! Windward Pacific walls support two competing forms. Broad, scalloped
//! skeletons build up around the lit shoulder of a pinnacle, and branching
//! fans lean into the current beyond the lower shelves. Settle on rendered
//! triangles so a tilted rock, a sand pocket and its overhang stay distinct.
use super::*;
use crate::island::{discoveries, pacific};

const Y: Vec3 = Vec3::Y;
struct Proposal {
    p: Vec3,
    n: Vec3,
    out: Vec3,
    scale: f32,
    weight: f32,
    tone: f32,
    key: u64,
    fan: bool,
}

pub(super) struct Nursery {
    seed: u64,
    center: Vec3,
    rng: Rng,
    sites: Vec<Proposal>,
}
impl Nursery {
    pub(super) fn new(seed: u64, i: i32, j: i32) -> Self {
        Self {
            seed,
            center: vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.),
            rng: Rng::new(world::key(seed, 0x6775_796f_7473, i, j, 0)),
            sites: vec![],
        }
    }
    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        if n.y < -0.09 || a.y.min(b.y).min(c.y) > -3. || a.y.max(b.y).max(c.y) < -82. {
            return;
        }
        // The upper shoulders are narrow compared with the scarp below.
        // Give those small triangles a chance to recruit young colonies.
        let crown = ramp(23., 8., -(a.y + b.y + c.y) / 3.);
        let trials = (area * (0.288 + 0.92 * crown) + self.rng.f32()).min(25.) as usize;
        for _ in 0..trials {
            let p = a.lerp(b.lerp(c, self.rng.f32()), self.rng.f32().sqrt());
            if !(-82.0..-3.).contains(&p.y) {
                continue;
            }
            let bed = pacific::sample(self.seed, p);
            if bed.reef < 0.08 || bed.sand > 0.42 {
                continue;
            }
            let shelf = bed
                .tower
                .max(bed.drop * (0.44 + 0.56 * ramp(0.97, 0.44, n.y)));
            if shelf < 0.088 {
                continue;
            }
            let side = Y.cross(bed.out);
            // Pigment runs along a ledge. Fine variations remain independent
            // between colonies, while empty fissures continue through a turn.
            let x = p.dot(side) + 0.43 * p.y;
            let y = p.dot(bed.out) * 0.46 + p.y;
            let band = vnoise2(x * 0.096, y * 0.165, self.seed as u32 ^ 0x6393);
            let crack = vnoise2(x * 0.31 + band, y * 0.23, self.seed as u32 ^ 0x1c09);
            let tint = vnoise2(x * 0.065, y * 0.12, self.seed as u32 ^ 0x81cf);
            let vigor = ramp(0.19, 0.69, band * 0.72 + crack * 0.28);
            let ridge = ramp(0.08, 0.68, shelf);
            if !self.rng.chance((0.14 + 0.93 * vigor) * ridge) {
                continue;
            }
            let shade = ramp(16., 48., -p.y);
            let fan = self
                .rng
                .chance(0.13 + 0.35 * bed.drop + 0.21 * shade + 0.23 * (1. - n.y) + 0.21 * crack);
            let scale = (1.36 + 3.67 * self.rng.f32().powf(1.12))
                * (0.66 + 0.37 * vigor)
                * (0.67 + 0.38 * ridge);
            let scale = scale.min((-p.y - 0.96) * 0.85);
            if scale < 1.23 {
                continue;
            }
            self.sites.push(Proposal {
                p,
                n,
                out: bed.out,
                scale,
                fan,
                tone: tint + 0.09 * self.rng.sym(),
                weight: 0.097 * scale
                    + 0.27 * vigor
                    + (0.21 + 0.85 * crown) * bed.tower
                    + 0.81 * self.rng.f32(),
                key: self.rng.next_u64(),
            });
        }
    }
    pub(super) fn grow(
        mut self,
        m: &mut Mesh,
        crowns: &mut ledges::Occupied,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        if self.sites.is_empty() {
            return;
        }
        self.sites
            .sort_unstable_by(|a, b| b.weight.total_cmp(&a.weight));
        let trace = std::env::var_os("MOONVEIL_PACIFIC_LOG").is_some();
        let start = m.vtx.len();
        let free = |point: Vec3, r: f32| {
            let d = point - self.center;
            point.y + r < -0.55
                && d.x.abs().max(d.z.abs()) + r < 31.98
                && !clearance::reserved(point, r + 0.07)
                && !discoveries::bed_reserved(point, r + 0.08)
                && !border(point, r + 0.08)
                && !schools.iter().any(|s| s.overlaps(point, r + 0.08))
                && clearance::resident_clear(point, r)
        };
        for site in self.sites {
            if m.vtx.len() - start > 229000 {
                break;
            }
            let Proposal {
                p,
                n,
                scale,
                fan,
                key,
                ..
            } = site;
            if crowns.intersects(p + n * 0.26, 0.133)
                || !terrain::safe(p + n * 0.39)
                || !free(p, 0.29)
                || habitat::sample(p + n * 0.51).weights[4] < 0.16
            {
                continue;
            }
            for span in [scale, scale * 0.58, scale * 0.32] {
                let low = span < 1.24;
                if span < 0.57 || (low && p.y < -27.) {
                    continue;
                }
                let f = orient(&site, span);
                let focus = p + f.n * span * if fan { 0.53 } else { 0.33 };
                let reach = span * if fan { 0.79 } else { 0.72 };
                if crowns.intersects(focus, span * 0.47)
                    || !terrain::safe(focus)
                    || !free(focus, reach)
                {
                    continue;
                }
                let (at, ix, b, s) = (m.vtx.len(), m.idx.len(), m.blocks.len(), m.soft.len());
                let mut g = Rng::new(key);
                if low {
                    thicket(m, &f, n, &mut g, span);
                } else if fan {
                    plume(m, &f, n, &mut g);
                    thicket(m, &f, n, &mut g, span * 0.39);
                } else {
                    terrace(m, &f, n, &mut g);
                    thicket(m, &f, n, &mut g, span * 0.35);
                }
                let hit = m.soft[s..]
                    .iter()
                    .chain(&m.blocks[b..])
                    .any(|&(center, r)| !free(center, r))
                    || m.vtx[at..].iter().step_by(31).any(|v| {
                        let q = Vec3::from(v.p);
                        (q - p).dot(n) > 0.32 && !terrain::safe(q)
                    });
                if hit {
                    m.vtx.truncate(at);
                    m.idx.truncate(ix);
                    m.blocks.truncate(b);
                    m.soft.truncate(s);
                    continue;
                }
                for &(c, r) in &m.soft[s..] {
                    crowns.mark(c, r * 0.75);
                }
                if span > 1.89 {
                    // Positive v looks across the fan's broad face. The
                    // shoulder can also be viewed along its upper lamina.
                    let view = if fan {
                        (f.v + f.n * 0.27).normalize()
                    } else {
                        (f.v + f.n * 0.81).normalize()
                    };
                    m.features.push((focus, view, span, 9));
                }
                if trace {
                    eprintln!(
                        "Pinnacle {} {} {} {span} {}",
                        focus.x,
                        focus.y,
                        focus.z,
                        if low {
                            "thicket"
                        } else if fan {
                            "fan"
                        } else {
                            "table"
                        }
                    );
                }
                break;
            }
        }
    }
}

// Small branching colonies fill gaps on the windward crest. Older fans
// and table skeletons retain an asymmetric collar of younger growth.
fn thicket(m: &mut Mesh, f: &Face, n: Vec3, g: &mut Rng, q: f32) {
    let start = m.vtx.len();
    let axis = (n + Y * 0.31).normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let color = [0xe94b23, 0x39ad9a, 0xf87948, 0xcb437e, 0xd19436][g.below(5)];
    let blush = rgb(color).lerp(f.base, 0.25);
    let tip = blush.lerp(rgb(0xffeac3), 0.71);
    let stone = rgb(0x72424b).lerp(blush, 0.39);
    let phase = g.range(0., TAU);
    let size = g.range(0.86, 1.13);
    let foot = f.p + axis * q * 0.067;
    let root = f.p - n * 0.074;
    let extent = q * size;
    branch(
        m,
        &[root, foot, foot + axis * q * 0.08],
        q * 0.196,
        9,
        stone * 0.69,
        blush * 0.72,
        0.094,
    );
    let k = 6 + g.below(5);
    for i in 0..k {
        let angle = phase + i as f32 * 2.39996 + g.sym() * 0.28;
        let (sn, cs) = angle.sin_cos();
        let d = u * cs + v * sn;
        let side = axis.cross(d);
        let radius = g.range(0.18, 0.37);
        let outside = foot + (d * radius + axis * (0.097 + 0.059 * cs)) * extent;
        let crown = outside + (d * 0.062 + axis * g.range(0.124, 0.34)) * extent;
        let joint = outside.lerp(crown, 0.51);
        let ruby = blush.lerp(tip, g.range(0.03, 0.39));
        branch(
            m,
            &[
                foot,
                foot.lerp(outside, 0.56) - axis * q * 0.038,
                outside,
                joint,
                crown,
            ],
            q * g.range(0.036, 0.068),
            5,
            stone,
            ruby,
            f.glow * 0.64,
        );
        for sign in [-1., 1.] {
            let from = if sign < 0. { outside } else { joint };
            let fork = from + (side * sign * 0.112 + d * 0.07 + axis * 0.067) * extent;
            let end = fork + (axis * g.range(0.068, 0.17) + d * 0.033) * extent;
            branch(
                m,
                &[from, fork, end],
                q * 0.029,
                5,
                ruby,
                tip,
                f.glow * 0.91,
            );
        }
    }
    skeleton(m, start, q * 0.71);
    envelope(m, start, f.p + axis * (q * 0.24));
}

fn rgb(hex: u32) -> Vec3 {
    vec3(
        (hex >> 16) as f32,
        ((hex >> 8) & 255) as f32,
        (hex & 255) as f32,
    ) / 255.
}

fn orient(site: &Proposal, q: f32) -> Face {
    let mut g = Rng::new(site.key ^ 0x235419);
    let Proposal {
        p,
        n,
        out,
        fan,
        tone,
        ..
    } = *site;
    let (body, tip) = match (fan, tone) {
        (true, h) if h < 0.31 => (0xef5428, 0xffe489),
        (true, h) if h < 0.53 => (0xda1642, 0xffaf79),
        (true, h) if h < 0.71 => (0xdc3880, 0xffc2c4),
        (true, _) => (0xff771e, 0xfff6ae),
        (false, h) if h < 0.32 => (0x4971ab, 0xa8f6ff),
        (false, h) if h < 0.56 => (0x149992, 0xbdfce4),
        (false, h) if h < 0.71 => (0x7164c0, 0xffc5eb),
        (false, _) => (0x38afc5, 0xfdedba),
    };
    let direction = if n.y > 0.92 {
        out
    } else {
        n.with_y(0.).normalize()
    };
    let az = g.sym() * if n.y > 0.91 { 1.58 } else { 0.46 };
    let front = direction * az.cos() + Y.cross(direction) * az.sin();
    let up = (n + Y * if fan { 0.87 } else { 0.26 }).normalize();
    let u = up.cross(front).normalize();
    Face {
        p,
        n: up,
        u,
        v: u.cross(up),
        scale: q,
        base: rgb(body) * g.range(0.88, 1.12),
        edge: rgb(tip),
        glow: g.range(0.51, 0.71) * (1. - 0.23 * ramp(14., 41., -p.y)),
    }
}

// Every flexible branch of a fan bends in the same field. Its excursion
// depends on distance from the holdfast, so the nodes stay connected even
// when two branchlets were evaluated by different calls.
fn envelope(m: &mut Mesh, first: usize, center: Vec3) {
    let radius = m.vtx[first..]
        .iter()
        .map(|v| Vec3::from(v.p).distance(center) + 1.12 * v.motion[0])
        .fold(0., f32::max);
    m.soft_block(center, radius + 0.026);
}

// A swimmer can look over, below or beside the shelf. Cover the actual
// calcium skeleton, including the ruffled margin, instead of stopping the
// swimmer near the outer extent of the whole colony's motion reservation.
fn skeleton(m: &mut Mesh, first: usize, width: f32) {
    let radius = (width * 0.118).clamp(0.061, 0.188);
    let from = m.blocks.len();
    let mut contact = |point: Vec3| {
        if !m.blocks[from..]
            .iter()
            .rev()
            .any(|&(p, r)| p.distance_squared(point) < (r + 0.093).powi(2))
        {
            m.blocks.push((point, radius));
        }
    };
    for v in &m.vtx[first..] {
        contact(Vec3::from(v.p));
    }
    // A triangle on a very broad plate may still have room for an eye
    // between the corners. Test its middle and any widely spaced edges.
    for tri in m.idx.rchunks_exact(3) {
        if (tri[0] as usize) < first {
            break;
        }
        let at = |k: usize| Vec3::from(m.vtx[tri[k] as usize].p);
        let [a, b, c] = [at(0), at(1), at(2)];
        let longest = a
            .distance_squared(b)
            .max(b.distance_squared(c))
            .max(c.distance_squared(a));
        if longest > 0.186 * 0.186 {
            contact((a + b + c) / 3.);
            if longest > 0.30 * 0.30 {
                for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                    if tri[i] < tri[j] && at(i).distance_squared(at(j)) > 0.3 * 0.3 {
                        contact(at(i).lerp(at(j), 0.5));
                    }
                }
            }
        }
    }
}

// A tapering calcium branch. The last ring swells around the living tip.
// The tangent is built from the current branch's neighbours, including
// the first and last points. A persistent side keeps the seam from rolling.
fn branch(m: &mut Mesh, spine: &[Vec3], width: f32, sides: u32, ink: Vec3, tip: Vec3, glow: f32) {
    let mut reference = (spine[1] - spine[0]).normalize().any_orthonormal_vector();
    let mut previous = 0;
    for (k, &p) in spine.iter().enumerate() {
        let t = k as f32 / (spine.len() - 1) as f32;
        let axis = (spine[(k + 1).min(spine.len() - 1)] - spine[k.saturating_sub(1)]).normalize();
        let side = axis
            .cross(reference)
            .try_normalize()
            .unwrap_or_else(|| axis.any_orthonormal_vector());
        reference = side.cross(axis);
        let ring = m.vtx.len() as u32;
        let rad = width * (0.32 + 0.68 * (1. - t).powf(1.5) + 0.14 * t.powi(9));
        let blush = 0.37 * t.sqrt() + 0.63 * t.powi(3);
        let col = ink.lerp(tip, blush);
        for j in 0..sides {
            let theta = TAU * j as f32 / sides as f32;
            let normal = reference * theta.cos() + side * theta.sin();
            let v = m.v(p + rad * normal, normal, col, 6., 0.64 + 0.36 * t);
            m.motion([0., 0., 0., glow * (0.18 + 0.64 * blush)]);
            if k > 0 {
                let next = (j + 1) % sides;
                m.quad(previous + j, previous + next, ring + next, v);
            }
        }
        if k + 1 == spine.len() {
            let cap = m.v(p + axis * rad * 0.81, axis, tip, 6., 1.);
            m.motion([0., 0., 0., glow]);
            for j in 0..sides {
                m.tri(ring + j, ring + (j + 1) % sides, cap);
            }
        }
        previous = ring;
    }
}

// The fan spreads like an open hand. Curved combs alternate on opposite
// sides of the leading fingers. Occasional grafts connect the inner ribs
// while the edge remains feathery. Neighbouring fingers share enough
// wave phase to move as a continuous organism.
fn plume(m: &mut Mesh, f: &Face, n: Vec3, g: &mut Rng) {
    let q = f.scale;
    let phase = g.f32() * TAU;
    let bend = g.range(0.073, 0.21) * if g.chance(0.5) { 1. } else { -1. };
    let splay = g.range(0.40, 0.64);
    let finger_count = 7 + g.below(4);
    let start = m.vtx.len();
    let base = f.p + f.n * (q * 0.136);
    let stalk = [f.p - n * 0.115, f.p, f.p + f.n * (q * 0.069), base];
    branch(m, &stalk, 0.045 * q, 9, f.base * 0.23, f.base * 0.91, 0.14);
    m.block(f.p + f.n * (0.037 * q), 0.045 * q);
    let mut prior = [Vec3::ZERO; 11];
    for i in 0..finger_count {
        let u = 2. * i as f32 / (finger_count - 1) as f32 - 1.;
        let h = 0.82 - 0.33 * u * u + 0.064 * (u * 7.7 + phase).sin() + g.sym() * 0.045;
        let dieback = if g.chance(0.12) {
            g.range(0.63, 0.86)
        } else {
            1.
        };
        let roll = g.sym() * 0.047;
        let wine = f.base.lerp(f.edge, g.range(0.08, 0.36));
        let mut path = [base; 11];
        for (k, slot) in path.iter_mut().enumerate().skip(1) {
            let t = dieback * k as f32 / 10.;
            let x = splay * u * (0.67 + 0.57 * t - 0.23 * t * t)
                + roll * (3.1 * t).sin()
                + g.sym() * 0.014;
            let y = h * (1.08 - 0.08 * t);
            let z = t
                * (bend * (0.62 * u + 0.59 * (phase + 4.6 * u + 3.7 * t).cos()) + g.sym() * 0.028);
            *slot = base + (f.u * x + f.n * y + f.v * z) * q * t;
        }
        branch(
            m,
            &path,
            q * g.range(0.014, 0.024),
            6,
            f.base * 0.41,
            f.edge,
            f.glow,
        );
        for k in 2..10 {
            let t = k as f32 / 10.;
            let p = path[k];
            let axis = (path[k + 1] - p).normalize();
            let side = axis.cross(f.v).normalize() * if (k + i) % 2 == 0 { 1. } else { -1. };
            let open = g.range(0.39, 0.97);
            let forward = q * g.range(0.085, 0.195) * dieback * (1.09 - 0.24 * t);
            let bias = f.v * (g.sym() * 0.52);
            let tip = p + (axis + side * open + bias) * forward;
            let node = p.lerp(tip, 0.51) + side * (forward * 0.167);
            let hue = wine.lerp(f.edge, 0.35 * t);
            branch(
                m,
                &[p, node, tip],
                q * 0.011,
                5,
                f.base * 0.64,
                hue,
                f.glow * 0.89,
            );
            if k > 3 && g.chance(0.75) {
                let top = tip + forward * (axis * 0.45 - side * 0.23 + bias * 0.43);
                branch(
                    m,
                    &[node, tip.lerp(top, 0.26) - side * (0.23 * forward), top],
                    q * 0.0073,
                    4,
                    wine,
                    f.edge,
                    f.glow,
                );
            }
            if i > 0 && k < 8 && g.chance(0.54 - 0.16 * t) {
                let q0 = prior[k - 1].lerp(prior[k], g.range(0.29, 1.));
                let mid = q0.lerp(p, 0.48) + axis * (0.026 * q);
                branch(
                    m,
                    &[p, mid, q0],
                    q * 0.009,
                    4,
                    f.base * 0.56,
                    wine,
                    f.glow * 0.39,
                );
            }
        }
        prior = path;
    }
    let speed = g.range(0.17, 0.49);
    for v in &mut m.vtx[start..] {
        let d = Vec3::from(v.p) - f.p;
        let height = (d.dot(f.n) / q).max(0.);
        let arm = (height + 0.46 * d.dot(f.u).abs() / q).min(1.08);
        v.motion[0] = (0.081 * q).min(0.284) * arm * arm;
        v.motion[1] = phase;
        v.motion[2] = speed;
    }
    envelope(m, start, f.p + f.n * (q * 0.51));
}

// A plate curls under itself at the outer margin. Successive rings pass
// from the shaded skeleton, through the porcelain lip, over the irregular
// top and into the shallow central depression.
// radius, height, exposure of living tissue, fluorescence
const GROWTH: [[f32; 4]; 15] = [
    [0., -0.204, 0.04, 0.0],
    [0.25, -0.137, 0.13, 0.02],
    [0.58, -0.069, 0.23, 0.03],
    [0.81, -0.018, 0.32, 0.04],
    [0.93, 0.044, 0.53, 0.16],
    [0.984, 0.091, 0.87, 0.54],
    [1., 0.133, 1., 0.97],
    [0.985, 0.158, 0.98, 0.92],
    [0.949, 0.147, 0.76, 0.42],
    [0.879, 0.095, 0.58, 0.16],
    [0.765, 0.068, 0.52, 0.13],
    [0.649, 0.052, 0.47, 0.11],
    [0.461, 0.027, 0.39, 0.08],
    [0.202, 0.008, 0.28, 0.04],
    [0., 0.022, 0.23, 0.04],
];

fn plate(m: &mut Mesh, f: &Face, center: Vec3, forward: Vec3, width: f32, g: &mut Rng) {
    let axis = (Y + f.n * 0.32 + forward * g.range(-0.175, 0.135)).normalize();
    let u = axis.cross(forward).normalize();
    let v = u.cross(axis);
    let phase = g.range(0., TAU);
    let ridges = 5. + g.below(5) as f32;
    let pitch = g.range(0.74, 1.32);
    // Growth is one-sided on a crowded ledge. A partly shaded plate
    // recedes towards its trunk, leaving a kidney-shaped outline. An
    // exposed plate can send several longer lobes into the current.
    let shade = ramp(-0.45, 0.93, phase.cos());
    let fork = ramp(-0.24, 0.81, phase.sin());
    let aspect = g.range(0.59, 0.90) * (1. - 0.13 * fork);
    let color = f.base.lerp(f.edge, g.range(0.02, 0.27));
    let mantle = f.edge.lerp(vec3(1., 0.88, 0.65), g.range(0.06, 0.46));
    let span = if width > 1.18 { 54usize } else { 36 };
    let start = m.vtx.len();
    // A few sectors grow more quickly and buckle into folds. Continue
    // the same ribs around the upper and lower sides of the living edge.
    for (k, [r, height, t, lum]) in GROWTH.into_iter().enumerate() {
        for j in 0..span {
            let a = TAU * j as f32 / span as f32;
            let (sa, ca) = a.sin_cos();
            let rib = (ridges * a + phase - 0.71 * r).sin();
            let braid = (a * 13. + phase + 0.9 * r).cos();
            let tear = ((a * 3. + phase).sin().max(0.)).powi(8);
            let wave = (a * 2. + phase + 0.51 * r).cos();
            let cleft = (a * 4. + phase).cos().max(0.).powi(6);
            let flare = 1.
                + r * (0.063 * rib + 0.034 * braid - 0.124 * tear
                    + 0.038 * wave
                    + fork * (0.062 * wave - 0.23 * cleft)
                    + 0.107 * phase.sin() * sa);
            let inside = 1. - (0.26 + 0.37 * shade) * ca.min(0.).powi(2);
            let local = (u * sa + v * (ca * aspect)) * inside * flare * r;
            let undulation = (0.094 * wave + 0.065 * rib + 0.017 * braid - 0.041 * tear) * pitch;
            let lift = height * (1. - 0.29 * fork)
                + r * r
                    * (undulation
                        + 0.13 * sa
                        + 0.146 * ca
                        + 0.084 * fork * wave
                        + 0.054 * shade * rib);
            let p = center + (local + axis * lift) * width;
            let surface = color * (0.91 + 0.066 * rib + 0.058 * braid);
            let dye = (f.base * 0.41)
                .lerp(surface, ramp(0., 0.49, t))
                .lerp(mantle, ramp(0.63, 1., t));
            let id = m.v(p, axis, dye, 9., 0.42 + t * 0.58);
            m.motion([0., 0.75, 0., lum * f.glow]);
            if k > 0 {
                let next = (start + k * span + (j + 1) % span) as u32;
                let stride = span as u32;
                if k == 1 {
                    m.tri(id - stride, next, id);
                } else if k + 1 == GROWTH.len() {
                    m.tri(id - stride, next - stride, id);
                } else {
                    m.quad(id - stride, next - stride, next, id);
                }
            }
        }
    }
    // Shade the folds from their true derivatives, including at the seam.
    for row in 0..GROWTH.len() {
        for col in 0..span {
            let pos = |r: usize, c: usize| Vec3::from(m.vtx[start + r * span + c % span].p);
            let n = if row == 0 {
                -axis
            } else if row + 1 == GROWTH.len() {
                axis
            } else {
                let tangent = pos(row, col + 1) - pos(row, col + span - 1);
                let outward = pos(row + 1, col) - pos(row - 1, col);
                tangent.cross(outward).normalize()
            };
            m.vtx[start + row * span + col].n = n.to_array();
        }
    }
    // Polyps occur in comma-shaped runs along a broken rim. Smaller
    // upright branchlets colonise the older, inner part of the same disk.
    let birth = g.below(span);
    let raised = g.chance(0.51);
    let count = span / 2;
    for j in 0..count {
        let col = (birth + j * 2) % span;
        let row = if raised { 11 + g.below(2) } else { 9 };
        let point = &m.vtx[start + row * span + col];
        let p = Vec3::from(point.p);
        let up = (Vec3::from(point.n) + axis * 1.35).normalize();
        if !g.chance(0.32 + 0.56 * (j as f32 * 0.39 + phase).sin().abs()) {
            continue;
        }
        let d = (p - center).normalize();
        let size = if raised {
            g.range(0.058, 0.19)
        } else {
            g.range(0.028, 0.082)
        };
        let tip = p + (up + d * 0.23) * size * width;
        branch(
            m,
            &[p - up * 0.019 * width, p.lerp(tip, 0.67), tip],
            width * if raised { 0.024 } else { 0.016 },
            5,
            color * 0.88,
            mantle,
            f.glow * 0.74,
        );
    }
    skeleton(m, start, width);
    envelope(m, start, center);
}

// Calcified stems collect the same pitted tissue as the lip. Its
// exposed side follows the tilt of the skeleton instead of the camera.
fn encrust(m: &mut Mesh, start: usize, f: &Face) {
    for v in &mut m.vtx[start..] {
        let d = Vec3::from(v.p) - f.p;
        let flank = Vec3::from(v.n).dot(f.v);
        let ridge = (d.dot(f.n) * 18. + flank * 1.93).sin();
        let patina = 0.38 + 0.07 * flank + 0.032 * ridge;
        v.mat = 9.;
        v.motion = [0., 0.75, 0., 0.058];
        v.aux = 0.42 + 0.58 * patina;
        v.col = Vec3::from(v.col)
            .lerp(f.edge, 0.065 + 0.055 * ridge)
            .to_array();
    }
}

fn terrace(m: &mut Mesh, f: &Face, n: Vec3, g: &mut Rng) {
    let q = f.scale;
    let count = if q > 2.62 { 3 + g.below(2) } else { 2 };
    let start = m.vtx.len();
    let lean = (f.v.x * 3.4 + f.v.z * 1.9).sin();
    let stem = |t: f32| {
        f.p + q
            * (f.n * (0.098 + 0.29 * t)
                + Y * (0.055 + (0.21 + 0.037 * lean) * t)
                + f.u * (0.053 * (3.4 * t).sin() + 0.092 * lean * t * t))
    };
    let stem_points = [
        f.p - n * 0.14,
        f.p,
        stem(0.),
        stem(0.25),
        stem(0.5),
        stem(0.75),
        stem(1.),
    ];
    branch(m, &stem_points, 0.105 * q, 11, f.base * 0.24, f.base, 0.11);
    encrust(m, start, f);
    skeleton(m, start, q * 0.61);
    envelope(m, start, stem(0.32));
    let hand = if g.chance(0.5) { 1. } else { -1. };
    let side = f.u.with_y(0.).normalize();
    let forward = side.cross(Y);
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        let shift =
            hand * (if i % 2 == 0 { 1. } else { -1. }) * g.range(0.48, 1.18) * (1. - 0.49 * t)
                + 0.29 * lean * t;
        let outward = forward * shift.cos() + side * shift.sin();
        let width = q * g.range(0.39, 0.54) * (1. - 0.29 * t);
        let joint = stem(t);
        let center = joint + outward * width * (0.29 + 0.26 * (1. - t));
        let at = m.vtx.len();
        branch(
            m,
            &[joint, joint.lerp(center, 0.58) - Y * width * 0.059, center],
            width * 0.123,
            7,
            f.base * 0.37,
            f.base,
            0.09,
        );
        encrust(m, at, f);
        skeleton(m, at, width);
        envelope(m, at, joint.lerp(center, 0.5));
        plate(m, f, center, outward, width, g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_skeletons_and_fan_tips_stay_inside_swimming_reservations() {
        let mut g = Rng::new(418076);
        for i in 0..64 {
            let s = Proposal {
                p: vec3(g.sym() * 989., -16., g.sym() * 989.),
                n: if i % 7 == 0 {
                    Y
                } else {
                    vec3(g.sym(), g.range(-0.09, 1.), 0.39).normalize()
                },
                out: Vec3::Z,
                scale: g.range(1.22, 5.34),
                weight: 1.,
                tone: g.f32(),
                key: g.next_u64(),
                fan: i % 2 == 0,
            };
            let f = orient(&s, s.scale);
            let mut m = Mesh::default();
            if s.fan {
                plume(&mut m, &f, s.n, &mut g);
            } else {
                terrace(&mut m, &f, s.n, &mut g);
            }
            thicket(&mut m, &f, s.n, &mut g, s.scale * 0.39);
            assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
            assert!(m
                .vtx
                .iter()
                .any(|v| (Vec3::from(v.p) - s.p).dot(s.n) < -0.035));
            assert_eq!(m.vtx.iter().any(|v| v.motion[0] > 0.04), s.fan);
            if !s.fan {
                for tri in m.idx.chunks_exact(3).step_by(5) {
                    let center = tri
                        .iter()
                        .map(|&j| Vec3::from(m.vtx[j as usize].p))
                        .sum::<Vec3>()
                        / 3.;
                    assert!(m.blocks.iter().any(|&(p, r)| center.distance(p) < r + 0.17));
                }
            }
            for v in &m.vtx {
                assert!(Vec3::from(v.n).is_normalized());
                let pos = Vec3::from(v.p);
                assert!(m
                    .soft
                    .iter()
                    .any(|&(p, r)| pos.distance(p) + v.motion[0] * 1.12 <= r));
                assert!(v.col.iter().chain(&v.motion).all(|x| x.is_finite()));
            }
        }
    }
}
