//! Seeded beds of broad sea lettuce, feather algae, sea grapes, jointed
//! calcified fans and long ribbon grass. A stand shares prevailing flow,
//! but every holdfast finds and checks its own piece of actual terrain.
use super::*;
use std::f32::consts::PI;

const ALGAE: u64 = 0x53656147726f7665;
const LETTUCE: usize = 0;
const FEATHER: usize = 1;
const GRAPES: usize = 2;
const COINS: usize = 3;
const RIBBON: usize = 4;
const MID: f32 = 0.445;
const SPAN: f32 = 0.84;
// A row describes the local assemblage, biased by light, substrate
// and current. The same species has differently coloured strains.
const FORMS: [[usize; 8]; 7] = [
    [
        LETTUCE, FEATHER, GRAPES, COINS, LETTUCE, RIBBON, FEATHER, GRAPES,
    ],
    [
        RIBBON, RIBBON, FEATHER, GRAPES, COINS, COINS, LETTUCE, RIBBON,
    ],
    [
        LETTUCE, RIBBON, FEATHER, FEATHER, GRAPES, RIBBON, LETTUCE, COINS,
    ],
    [
        LETTUCE, GRAPES, GRAPES, COINS, COINS, RIBBON, FEATHER, LETTUCE,
    ],
    [
        COINS, COINS, RIBBON, FEATHER, GRAPES, LETTUCE, RIBBON, LETTUCE,
    ],
    [
        FEATHER, LETTUCE, COINS, GRAPES, FEATHER, FEATHER, RIBBON, GRAPES,
    ],
    [
        LETTUCE, COINS, RIBBON, FEATHER, RIBBON, GRAPES, FEATHER, LETTUCE,
    ],
];
const PALETTE: [[(u32, u32); 5]; 7] = [
    [
        (0x12645f, 0xa6ffc1),
        (0x3c248e, 0xf2adff),
        (0x296484, 0x72ffdd),
        (0x76336e, 0xffadc8),
        (0x295c37, 0x90df78),
    ],
    [
        (0x1e6424, 0xa3e43c),
        (0x29777a, 0x8affcb),
        (0xa72b3a, 0xff9c65),
        (0x256219, 0xd5ee70),
        (0x437d62, 0xa1fed0),
    ],
    [
        (0x924423, 0xf6c64e),
        (0x26671f, 0xb8ec50),
        (0x295140, 0x84ee93),
        (0x85293d, 0xd76a7b),
        (0x1a593b, 0x88bc5d),
    ],
    [
        (0x8f162a, 0xff792b),
        (0x912744, 0xfc9b9b),
        (0x703537, 0xfdc351),
        (0x254537, 0x90b459),
        (0x722424, 0xff8d44),
    ],
    [
        (0x1b6674, 0x8fe6d3),
        (0x104b36, 0x65d466),
        (0x705497, 0xe9c0fc),
        (0x97683c, 0xffce5c),
        (0x275e26, 0x9fff8b),
    ],
    [
        (0x36205f, 0xa294ff),
        (0x611f56, 0xff9cb2),
        (0x1b5c68, 0x67ffcf),
        (0x3e325d, 0xe1b9ff),
        (0x264083, 0x9bf7ff),
    ],
    [
        (0x174638, 0x6ddc83),
        (0x526221, 0xc9f260),
        (0x8c3549, 0xfa9e74),
        (0x165f54, 0x6eeec7),
        (0x587333, 0xd3c169),
    ],
];

fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32) / 255.
}
struct Holdfast {
    root: Vec3,
    up: Vec3,
    u: Vec3,
    v: Vec3,
    h: f32,
    lo: Vec3,
    hi: Vec3,
    phase: f32,
    style: usize,
}
impl Holdfast {
    fn new(p: Vec3, n: Vec3, h: f32, style: usize, ink: (u32, u32), phi: f32, flow: f32) -> Self {
        // Current combs the older plants down. A young shoot in the
        // lee grows more upright, and exposed siblings twist sideways.
        let bearing = flow + 1.1 * (phi * 13.4).sin();
        let lean = (0.034 + phi * 0.42) * n.y.clamp(0.35, 1.);
        let up =
            (n.lerp(Vec3::Y, 0.21) + vec3(bearing.cos(), 0., bearing.sin()) * lean).normalize();
        let u = up
            .cross(vec3(flow.cos(), 0., flow.sin()))
            .normalize_or(up.any_orthonormal_vector());
        let v = up.cross(u);
        Self {
            root: p - up * (0.021 * h),
            up,
            u,
            v,
            h,
            lo: rgb(ink.0),
            hi: rgb(ink.1),
            phase: phi,
            style,
        }
    }
    fn dir(&self, t: f32) -> Vec3 {
        self.u * t.cos() + self.v * t.sin()
    }
    fn vertex(&self, m: &mut Mesh, q: Vec3, n: Vec3, ink: Vec3, u: f32, t: f32) -> u32 {
        // The common coordinate q is relative to the holdfast in plant
        // heights. Two branches meeting at q have identical stiffness.
        let e = (q.dot(self.up) - 0.062).clamp(0., 1.);
        let weight = e * (0.56 + 0.44 * e);
        let bent = weight * self.h.min(1.84) * [0.144, 0.128, 0.112, 0.081, 0.193][self.style];
        let i = m.v(
            self.root + q * self.h,
            n.normalize_or(self.up),
            ink,
            25. + self.style as f32,
            0.59 + 0.41 * e.sqrt(),
        );
        m.motion([u, t, self.phase, bent]);
        i
    }
    // A smooth tube along the axis, close enough at its ends for a
    // tapered side branch to meet the parent without a hard seam.
    fn stalk(&self, m: &mut Mesh, a: Vec3, b: Vec3, r: f32) {
        let axis = (b - a).normalize_or(self.up);
        let x = axis.any_orthonormal_vector();
        let y = axis.cross(x);
        let start = m.vtx.len() as u32;
        for t in [0., 1.] {
            let center = a.lerp(b, t);
            for k in 0..5 {
                let angle = TAU * k as f32 / 5.;
                let n = x * angle.cos() + y * angle.sin();
                let i = self.vertex(
                    m,
                    center + n * r * (1. - t * 0.27),
                    n,
                    self.lo.lerp(self.hi, 0.38 * center.dot(self.up)),
                    0.,
                    t,
                );
                if t > 0. {
                    let j = start + 5 + (k + 1) % 5;
                    m.quad(i - 5, j - 5, j, i);
                }
            }
        }
    }
    // Curved leaves with a central rib, rolled margins and scalloped
    // edges. A broad fan has more cross sections than a tiny pinnule.
    fn leaf(
        &self,
        m: &mut Mesh,
        bottom: Vec3,
        rise: Vec3,
        side: Vec3,
        bend: Vec3,
        width: f32,
        rows: u32,
        detail: bool,
        phase: f32,
        vigor: f32,
    ) {
        let count = if detail && self.style == LETTUCE {
            8
        } else if detail {
            6
        } else {
            2
        };
        let wide = self.style == LETTUCE;
        let blade = self.style == RIBBON;
        let pad = self.style == COINS;
        let tip = self.hi.lerp(self.lo, 0.23 * (1. - vigor));
        let start = m.vtx.len();
        let tilt = if pad {
            0.22
        } else if wide {
            0.67
        } else {
            0.27
        };
        let arc = |t: f32| {
            bottom
                + rise * t
                + bend * (t * t)
                + side * (width * tilt * (t * 5.64 + phase).sin() * t)
        };
        for row in 0..=rows {
            let t = row as f32 / rows as f32;
            let axis = (arc(t + 0.004) - arc(t - 0.004)).normalize_or(self.up);
            let offset = (side - axis * axis.dot(side)).normalize_or(axis.any_orthonormal_vector());
            let twist = tilt * ((t * 6.68 + phase).sin() + 0.44 * t);
            let u = offset * twist.cos() + axis.cross(offset) * twist.sin();
            let f = axis.cross(u);
            let bulge = (PI * t).sin().max(0.);
            let profile = if wide {
                0.032 + bulge.powf(0.49) * (0.43 + 0.78 * t)
            } else if blade {
                0.11 + 0.86 * (1. - t).powf(0.37)
            } else if pad {
                0.053 + bulge.sqrt() * (0.78 + 0.43 * t)
            } else {
                0.043 + bulge.powf(0.67) * (1.1 - 0.28 * t)
            };
            let pigment = self.lo.lerp(
                tip,
                (0.075 + 0.85 * t + 0.045 * (t * 12. + phase).sin()).clamp(0., 1.),
            );
            let center = arc(t);
            for j in 0..=count {
                let x = 2. * j as f32 / count as f32 - 1.;
                let edge = x.abs();
                let wave = if wide {
                    (t * 21. + phase + x * 2.7).cos()
                } else if blade {
                    0.6 * (t * 18. + phase).sin()
                } else {
                    0.22 * (t * 11. + phase).cos()
                };
                let w = width * profile;
                let lip = wave * edge * edge;
                let pleat = if pad {
                    0.078 * (x * 12. + phase).cos()
                } else {
                    0.
                };
                let displacement = x * x * 0.23 + lip * 0.259 + pleat;
                let q = center + u * (x * w * (1. + 0.14 * lip)) + f * w * displacement;
                let mut ink = pigment.lerp(tip, 0.44 * edge.powi(4));
                ink *= 0.93 + 0.16 * (1. - edge) + wave * 0.055;
                let norm = f - u * (0.46 * x + 0.56 * x * wave);
                let i = self.vertex(m, q, norm, ink, x, t);
                if row > 0 && j > 0 {
                    m.quad(i - count - 2, i - 1, i, i - count - 1);
                }
            }
        }
        // Surface normals from the bent mesh keep the folds coherent
        // with the reflective edge at glancing viewing angles.
        if detail {
            let n = (count + 1) as usize;
            let last = rows as usize;
            for row in 0..=last {
                for j in 0..n {
                    let at = |k: usize, l: usize| Vec3::from(m.vtx[start + k * n + l].p);
                    let across = at(row, (j + 1).min(n - 1)) - at(row, j.saturating_sub(1));
                    let along = at((row + 1).min(last), j) - at(row.saturating_sub(1), j);
                    let a = &mut m.vtx[start + row * n + j];
                    a.n = along.cross(across).normalize_or(Vec3::from(a.n)).into();
                }
            }
        }
    }
    fn rosette(&self, m: &mut Mesh, g: &mut Rng) {
        let ribbon = self.style == RIBBON;
        let leaves = if ribbon {
            9 + g.below(6)
        } else {
            5 + g.below(4)
        };
        let rich = self.h > 0.68;
        let phase = g.f32() * TAU;
        for i in 0..leaves {
            let a = phase + i as f32 * 2.399963 + g.sym() * 0.23;
            let radial = self.dir(a);
            let side = self.up.cross(radial);
            let age = i as f32 / leaves as f32;
            let run = if ribbon {
                0.153 + 0.28 * age
            } else {
                0.23 + 0.34 * age
            };
            let lift = if ribbon {
                0.99 - 0.24 * age
            } else {
                0.94 - 0.36 * age
            };
            let size = g.range(0.76, 1.);
            // Arch, then curl the outer blades down. Keep the tighter
            // centre leaves young and erect.
            let arch = age * g.range(0.38, 0.69);
            let rise = (self.up * (lift - 0.17 * run + arch) + radial * run * 0.35) * size;
            let bend =
                (radial * run * 0.67 - self.v * 0.078 - self.up * (age * 0.15 + arch)) * size;
            let blade = if ribbon {
                g.range(0.022, 0.054)
            } else {
                g.range(0.126, 0.247)
            };
            let stem = radial * if ribbon { 0.096 * age } else { 0.026 * age };
            self.leaf(
                m,
                stem,
                rise,
                side,
                bend,
                blade * size,
                if ribbon {
                    14
                } else if rich {
                    31
                } else {
                    14
                },
                rich && !ribbon,
                a,
                size,
            );
        }
    }
    fn feather(&self, m: &mut Mesh, g: &mut Rng) {
        let phase = g.f32() * TAU;
        let count = if self.h > 1.1 { 4 } else { 3 };
        for j in 0..count {
            let a = phase + TAU * j as f32 / count as f32 + g.sym() * 0.21;
            let dir = self.dir(a);
            let spread = if j == 0 { 0.086 } else { g.range(0.26, 0.42) };
            let size = if j == 0 { 0.98 } else { g.range(0.64, 0.87) };
            let bow = if j == 0 { 0.09 } else { 0.41 + 0.21 * a.sin() };
            let stalk = |t: f32| {
                (self.up * (0.98 * t + bow * t * (0.87 - t) - 0.066 * t * t)
                    + dir * (spread * t * (0.41 + 0.59 * t))
                    - self.v * (0.091 * t * t))
                    * size
            };
            let pairs = if self.h > 1.1 { 10 } else { 7 };
            let axis = stalk(1.).normalize();
            for k in 0..pairs {
                let t = k as f32 / pairs as f32;
                self.stalk(
                    m,
                    stalk(t),
                    stalk((k + 1) as f32 / pairs as f32),
                    0.014 * (1. - 0.43 * t),
                );
                if k == 0 {
                    continue;
                }
                let x = self.dir(a + 1.42 + 0.65 * t);
                let z = x.cross(axis).normalize_or(self.v);
                let blade = size * (0.38 + 0.63 * (PI * t).sin());
                for sign in [-1., 1.] {
                    let at = stalk(t + 0.019 * sign);
                    let rise = (x * (sign * 0.205) + axis * 0.16) * blade;
                    let curl = (z * g.sym() * 0.067 - axis * (0.132 - 0.128 * t)) * blade;
                    self.leaf(
                        m,
                        at,
                        rise,
                        axis,
                        curl,
                        (0.045 + 0.01 * a.sin()) * blade,
                        5,
                        false,
                        a + t,
                        0.51 + t * 0.55,
                    );
                }
            }
            self.leaf(
                m,
                stalk(0.941),
                axis * 0.092,
                self.dir(a),
                dir * 0.035,
                0.025,
                3,
                false,
                a,
                1.,
            );
        }
    }
    fn berry(&self, m: &mut Mesh, center: Vec3, s: f32, axis: Vec3) {
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let start = m.vtx.len() as u32;
        let (sides, rings) = if self.h > 0.76 { (10, 5) } else { (8, 4) };
        for j in 0..rings {
            let lat = PI * ((j + 1) as f32 / (rings + 1) as f32 - 0.5);
            let q = lat.sin();
            for k in 0..sides {
                let a = k as f32 * TAU / sides as f32;
                let lateral = (u * a.cos() + v * a.sin()) * lat.cos();
                let p = center + (lateral + axis * q * 1.26) * s;
                let n = lateral + axis * q * 0.82;
                let ink = self
                    .lo
                    .lerp(self.hi, 0.47 + 0.27 * q + 0.17 * n.dot(self.up));
                let i = self.vertex(m, p, n, ink, a.cos() * lat.cos(), 0.5 + q * 0.5);
                if j > 0 {
                    let next = start + sides * j + (k + 1) % sides;
                    m.quad(i - sides, next - sides, next, i);
                }
            }
        }
        let a = self.vertex(m, center - axis * s * 1.26, -axis, self.lo, 0., 0.);
        let b = self.vertex(m, center + axis * s * 1.26, axis, self.hi, 0., 1.);
        let top = start + (rings - 1) * sides;
        for i in 0..sides {
            m.tri(a, start + (i + 1) % sides, start + i);
            m.tri(b, top + i, top + (i + 1) % sides);
        }
    }
    fn vines(&self, m: &mut Mesh, g: &mut Rng) {
        let phase = g.f32() * TAU;
        let count = 4 + g.below(3);
        for j in 0..count {
            let a = phase + j as f32 * 2.399963;
            let dir = self.dir(a);
            let h = if j == 0 { 0.92 } else { g.range(0.42, 0.78) };
            let extent = if j == 0 { 0.081 } else { g.range(0.18, 0.41) };
            let steps = if h > 0.63 { 9 } else { 6 };
            let stem = |t: f32| {
                self.up * (h * t) + dir * (extent * t * (1.28 - t * 0.28)) + self.v * 0.07 * t * t
            };
            for k in 0..steps {
                let t = k as f32 / steps as f32;
                let at = stem(t);
                self.stalk(
                    m,
                    at,
                    stem((k + 1) as f32 / steps as f32),
                    0.017 - 0.008 * t,
                );
                if k == 0 {
                    continue;
                }
                for f in 0..2 {
                    let limb = (self.dir(a + 2.41 * k as f32 + f as f32 * PI)
                        + self.up * g.range(0.29, 0.89))
                    .normalize();
                    let r = (0.039 + 0.013 * (PI * t).sin()) * g.range(0.75, 1.07);
                    let d = 0.46 * r;
                    let node = at + limb * d;
                    self.stalk(m, at, node + limb * r * 0.45, 0.009);
                    self.berry(m, node + limb * r * 0.94, r, limb);
                }
            }
            self.berry(m, stem(1.), 0.033, self.up);
        }
    }
    fn plates(&self, m: &mut Mesh, g: &mut Rng) {
        let phase = g.f32() * TAU;
        for k in 0..5 {
            let a = k as f32 * 2.39996 + phase;
            let dir = self.dir(a);
            let side = self.up.cross(dir);
            let age = 0.95 - 0.093 * k as f32;
            let axis = self.up * age + dir * (1. - age);
            let mut p = Vec3::ZERO;
            for row in 0..4 {
                let rise = axis * 0.223;
                let curl = dir * 0.059 + self.v * (0.029 * (a + row as f32).sin());
                self.leaf(
                    m,
                    p,
                    rise,
                    side,
                    curl,
                    0.098,
                    6,
                    self.h > 0.98,
                    a,
                    0.47 + 0.18 * row as f32,
                );
                // Begin the next pad below its parent's distal edge.
                let node = p + rise * 0.84 + curl * 0.68;
                if row != 0 && g.chance(0.73) {
                    let sign = if (k + row) % 2 == 0 { 1. } else { -1. };
                    self.leaf(
                        m,
                        node,
                        side * (0.146 * sign) + self.up * 0.127,
                        dir,
                        dir * 0.046,
                        0.088,
                        6,
                        false,
                        a + 2.,
                        0.81,
                    );
                }
                p = node;
            }
        }
    }
    // Outer, older leaves hug the attachment and shelter the smaller
    // buds. Their individual lengths stay below the fish clearance.
    fn basal_shoots(&self, m: &mut Mesh, g: &mut Rng) {
        let phase = g.f32() * TAU;
        let n = 4 + g.below(5);
        for i in 0..n {
            let a = phase + 2.4 * i as f32 + g.sym() * 0.21;
            let out = self.dir(a);
            let side = self.up.cross(out);
            let size = g.range(0.59, 1.12);
            let length = g.range(0.12, 0.31) * size;
            let lift = g.range(0.09, 0.22) * size;
            let width = if self.style == RIBBON { 0.025 } else { 0.055 };
            self.leaf(
                m,
                Vec3::ZERO,
                self.up * (lift + 0.23) + out * length * 0.31,
                side,
                out * length * 0.69 - self.up * 0.23,
                width * size,
                8,
                false,
                a,
                0.53 * size,
            );
        }
    }
    fn draw(&self, m: &mut Mesh, g: &mut Rng) {
        match self.style {
            FEATHER => self.feather(m, g),
            GRAPES => self.vines(m, g),
            COINS => self.plates(m, g),
            _ => self.rosette(m, g),
        }
        if self.h > 0.59 && self.style != GRAPES {
            self.basal_shoots(m, g);
        }
    }
}

// Independent ray through each neighbourhood. Reserve the complete
// swept silhouette for fish. The diver can brush aside flexible tissue.
struct Ground<'a, F> {
    seed: u64,
    center: Vec3,
    occupied: &'a mut ledges::Occupied,
    schools: &'a [clearance::Orbit],
    border: &'a F,
    trace: bool,
}
impl<F: Fn(Vec3, f32) -> bool> Ground<'_, F> {
    fn inside(&self, p: Vec3, r: f32) -> bool {
        let d = (p - self.center).abs();
        d.x.max(d.z) + r < 31.995 && p.x.abs().max(p.z.abs()) + r < 1022.
    }
    fn bed(&self, x: Vec3) -> Option<(Vec3, Vec3)> {
        if !self.inside(x, 0.12) {
            return None;
        }
        let (p, n) = terrain::bed_contact(x.x, x.z);
        if !(-119.5..-0.97).contains(&p.y) || n.y < 0.21 {
            return None;
        }
        Some((p, n))
    }
    fn plant(
        &mut self,
        m: &mut Mesh,
        plant: &Holdfast,
        biome: usize,
        near_pearls: bool,
        g: &mut Rng,
    ) -> bool {
        let h = plant.h;
        let r = h * SPAN + 0.012;
        let mid = plant.root + plant.up * (MID * h);
        if mid.y + r > -0.47
            || !self.inside(mid, r)
            || self.occupied.intersects(mid, r * 0.78)
            || (self.border)(mid, r)
            || self.schools.iter().any(|path| path.overlaps(mid, r))
            || !clearance::resident_clear(mid, r)
            || clearance::reserved(mid, r)
            || (!near_pearls && discoveries::bed_reserved(mid, r))
            || !terrain::sphere_clear(mid, h * 0.32)
            || !terrain::sphere_clear(plant.root + plant.up * (0.76 * h), h * 0.49)
        {
            return false;
        }
        let at = m.vtx.len();
        let idx = m.idx.len();
        plant.draw(m, g);
        // Flexible tissue uses a single sphere per clump. Include the full
        // per-vertex motion, even for broad, drooping outer leaves.
        if m.vtx[at..].iter().any(|v| {
            let limit = r - v.motion[3];
            Vec3::from(v.p).distance_squared(mid) > limit * limit
        }) {
            m.vtx.truncate(at);
            m.idx.truncate(idx);
            return false;
        }
        m.soft_block(mid, r);
        // Soft fronds can interleave. Only the denser core is unavailable
        // to new shoots. Animals still get the full envelope above.
        self.occupied.mark(mid, r * 0.36);
        if self.trace {
            eprintln!(
                "Plant {} {} {:?} {:?} {}",
                plant.style, biome, plant.root, plant.up, h
            );
        }
        true
    }
    fn group(&mut self, m: &mut Mesh, p: Vec3, near_pearls: bool, key: u64) {
        let Some((p, n)) = self.bed(p) else {
            return;
        };
        let mut g = Rng::new(key);
        let env = habitat::sample(p + n * 0.44);
        let id = if near_pearls { 0 } else { env.dominant() };
        let grove = ecology::grove(self.seed, p, n, &env);
        let trace = p.x * 0.69 + p.z * 0.72;
        let shadow = p.z * 0.69 - p.x * 0.72;
        let shelf = vnoise2(
            trace * 0.087 + p.y * 0.061,
            shadow * 0.129,
            self.seed as u32 ^ 0x1c5d,
        );
        let flow = grove.flow + 1.33 * (shelf - 0.47);
        let wash = vnoise2(
            trace * 0.204 + flow * 0.29,
            shadow * 0.46 - p.y * 0.27,
            self.seed as u32 ^ 0x1857,
        );
        let age = ramp(0.27, 0.69, 0.58 * shelf + 0.37 * wash + 0.12 * env.shelter);
        if near_pearls {
            if !g.chance(0.27 + 0.71 * age) {
                return;
            }
        } else {
            let belt = ecology::settlement(self.seed, p);
            if !g.chance((0.084 + 0.90 * age * age + 0.22 * grove.cover) * (0.09 + 1.61 * belt)) {
                return;
            }
            if id == 3 && ember::sample(self.seed, p).lava > 0.38 {
                return;
            }
            if id == 1 && lagoon::sample(self.seed, p).channel > 0.71 {
                return;
            }
            if id == 4 && pacific::sample(self.seed, p).sand > 0.71 && !g.chance(0.13) {
                return;
            }
        }
        let color = if g.chance(0.48) {
            g.below(5)
        } else {
            ((shelf * 4.9 + grove.age * 1.23) as usize) % 5
        };
        let mut style = FORMS[id][g.below(8)];
        if n.y < 0.64 && style == RIBBON {
            style = LETTUCE;
        }
        if env.substrate < 0.18 && id != 5 && n.y > 0.86 && g.chance(0.57) {
            style = RIBBON;
        }
        let width = [1.07, 0.98, 1.26, 0.86, 1.17, 1.34, 1.04][id];
        let h = if near_pearls {
            if g.chance(0.42) {
                style = if g.chance(0.69) { LETTUCE } else { FEATHER };
                g.range(1.24, 1.97)
            } else {
                g.range(0.47, 1.28)
            }
        } else {
            let stature = if g.chance(0.16 + 0.19 * age) {
                g.range(1.47, 2.65)
            } else {
                g.range(0.55, 1.36)
            };
            (stature * width * (0.49 + age * 0.61)).min((-p.y - 0.59) * 0.67)
        };
        if h < 0.28 {
            return;
        }
        let members = if near_pearls {
            4 + g.below(5)
        } else {
            2 + g.below(5) + (4. * ecology::settlement(self.seed, p).powi(2)) as usize
        };
        let bend = vec3(flow.cos(), 0., flow.sin());
        let phase = g.f32() * TAU;
        for k in 0..members {
            let mut strain = Rng::new(world::mix(key ^ (k as u64 + 1957)));
            let ratio = if k == 0 { 1. } else { strain.range(0.27, 0.76) };
            let scale = h * ratio;
            if scale < 0.24 {
                continue;
            }
            let (q, up) = if k == 0 {
                (p, n)
            } else {
                let a = phase + 2.4 * k as f32 + strain.sym() * 1.13;
                let offset = (bend * (1.29 * a.cos()) + Vec3::Y.cross(bend) * a.sin())
                    * h
                    * (0.46 + 0.43 * (k as f32).sqrt())
                    * strain.range(0.71, 1.27);
                let Some((q, y)) = self.bed(p + offset) else {
                    continue;
                };
                if (q.y - p.y).abs() > 1.86 * h || y.dot(n) < 0.54 {
                    continue;
                }
                if near_pearls && !fringe(self.seed, q) {
                    continue;
                }
                if id == 3 && ember::sample(self.seed, q).lava > 0.38 {
                    continue;
                }
                (q, y)
            };
            let family = if k == 0 || strain.chance(0.62) {
                style
            } else {
                FORMS[id][strain.below(8)]
            };
            let tone = if k == 0 || strain.chance(0.71) {
                color
            } else {
                strain.below(5)
            };
            let mut plant =
                Holdfast::new(q, up, scale, family, PALETTE[id][tone], strain.f32(), flow);
            plant.lo *= strain.range(0.81, 1.06);
            plant.hi *= strain.range(0.87, 1.08);
            if k > 0 {
                // Understorey and new growth take a partial tint from
                // a neighbouring strain, retaining the patch identity.
                let other = PALETTE[id][(tone + 1 + k % 4) % 5];
                let tint = 0.53 * (1. - ratio);
                plant.lo = plant.lo.lerp(rgb(other.0), tint);
                plant.hi = plant.hi.lerp(rgb(other.1), tint);
            }
            self.plant(m, &plant, id, near_pearls, &mut strain);
        }
    }
}

// The normal exclusion zones protect the entire pearl landmarks.
// For their dedicated fringe, keep the sightline, mouth of the cave,
// feeding bench and pillars free. Only the low spill banks grow here.
fn margin(f: &nacre::Field, p: Vec3) -> bool {
    let d = (p - f.garden).with_y(0.);
    let side = d.dot(Vec3::Y.cross(f.along)).abs();
    let along = d.dot(f.along);
    if (-9.4..10.7).contains(&along) && (3.34..11.2).contains(&side) && d.length_squared() > 15.9 {
        return true;
    }
    let d = (p - f.shelf).with_y(0.);
    (2.47..11.5).contains(&d.dot(Vec3::Y.cross(f.along)).abs()) && d.dot(f.along).abs() < 11.8
}
fn fringe(seed: u64, p: Vec3) -> bool {
    nacre::fields(seed).iter().any(|f| margin(f, p))
}
pub(super) fn grow(
    m: &mut Mesh,
    crowns: &mut ledges::Occupied,
    i: i32,
    j: i32,
    schools: &[clearance::Orbit],
    border: &impl Fn(Vec3, f32) -> bool,
) {
    let center = vec3((i * 64 + 32) as f32, 0., (j * 64 + 32) as f32);
    let seed = world::active().seed;
    // The ledges grew after the larger crowns. Check all soft animal
    // clearings as well, before their temporary reservations are removed.
    for &(p, r) in m.soft.iter().chain(&m.blocks) {
        if r > 0.126 {
            crowns.mark(p, r);
        }
    }
    let mut bed = Ground {
        seed,
        center,
        occupied: crowns,
        schools,
        border,
        trace: std::env::var_os("MOONVEIL_FLORA_LOG").is_some(),
    };
    let before = m.vtx.len();
    for f in nacre::fields(seed) {
        for (part, p) in [f.garden, f.shelf].into_iter().enumerate() {
            if (p - center).abs().max_element() > 49. {
                continue;
            }
            for s in 0..64 {
                let key = world::mix(f.key ^ ALGAE ^ (s + part as u64 * 143));
                let mut g = Rng::new(key);
                let q =
                    p + f.along * g.range(-10., 11.) + Vec3::Y.cross(f.along) * g.range(-11., 11.);
                if bed.inside(q, 0.23) && margin(&f, q) {
                    bed.group(m, q, true, key);
                }
            }
        }
    }
    // Scrambled candidates avoid row patterns. Parents outside the plant
    // belt are rejected with their entire cluster. The cap cannot cut an
    // individual plant or give one side of the tile higher priority.
    for slot in 0..493 {
        if m.vtx.len() - before > 158_000 {
            break;
        }
        let key = world::key(seed, ALGAE, i, j, slot);
        let mut g = Rng::new(key);
        let p = center + vec3(g.sym() * 31.87, 0., g.sym() * 31.87);
        bed.group(m, p, false, key);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strains_keep_their_whole_swimming_envelopes() {
        let mut counts = [0; 5];
        let mut tally = [0; 5];
        for seed in [693417, 405, 2036] {
            for biome in 0..7 {
                for kind in 0..5 {
                    for k in 0..5 {
                        let key = world::key(seed, ALGAE, biome as i32, kind as i32, k);
                        let mut g = Rng::new(key);
                        let h = g.range(0.36, 2.53);
                        let root = vec3(g.range(-961., 961.), -30., g.range(-961., 961.));
                        let normal = vec3(g.sym(), g.range(0.56, 1.), g.sym()).normalize();
                        let plant = Holdfast::new(
                            root,
                            normal,
                            h,
                            kind,
                            PALETTE[biome][k as usize],
                            g.f32(),
                            g.range(0., TAU),
                        );
                        let mid = plant.root + plant.up * h * MID;
                        let mut m = Mesh::default();
                        plant.draw(&mut m, &mut g);
                        assert!(m.vtx.len() > 100);
                        assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
                        let mut reach = 0.0f32;
                        for v in &m.vtx {
                            let n = Vec3::from(v.n);
                            let p = Vec3::from(v.p);
                            assert!(p.is_finite() && n.is_finite() && n.is_normalized());
                            assert!(v.motion[3] >= 0.);
                            if p.distance(root) < 0.028 * h {
                                assert_eq!(v.motion[3], 0.);
                            }
                            reach = reach.max((p.distance(mid) + v.motion[3]) / h);
                        }
                        assert!(reach <= SPAN, "{kind} reached {reach}");
                        counts[kind] += m.vtx.len();
                        tally[kind] += 1;
                    }
                }
            }
        }
        assert!(tally.iter().all(|n| *n == 105));
        eprintln!("Plant vertices {:?} / 105", counts);
    }
}
