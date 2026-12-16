//! Reef-building corals, octocorals and anemones. All axes are expressed
//! in the local frame of the rock. No world-up rotation on a vertical wall.
use super::*;

const GOLD: f32 = 2.3999631;
fn rgb(h: u32) -> Vec3 {
    vec3((h >> 16) as f32, ((h >> 8) & 255) as f32, (h & 255) as f32) / 255.
}

// Colour pairs model pigment in the stalk and the actively growing edge.
// Nearby colonies may be different ages of one morph, or a new colour.
fn pigment(id: usize, k: usize, g: &mut Rng) -> (Vec3, Vec3) {
    let pairs = match id {
        0 => [
            (0x6532af, 0xffaff6),
            (0xa42c94, 0xffd2e4),
            (0x2b7198, 0x86fff9),
            (0x4c277e, 0xa9c6ff),
        ],
        1 => [
            (0xda3e50, 0xffd293),
            (0xa82b74, 0xffaed2),
            (0x269768, 0x8cffff),
            (0xe45317, 0xffea6c),
        ],
        2 => [
            (0x732b46, 0xfd856d),
            (0xb95b23, 0xffd93c),
            (0x238365, 0xaff38c),
            (0x786635, 0xfcd987),
        ],
        3 => [
            (0x991939, 0xff7347),
            (0x9f263e, 0xffb464),
            (0xe93d12, 0xffae2c),
            (0x8e2c68, 0xff9ac1),
        ],
        4 => [
            (0x5950d9, 0xfed5ff),
            (0x9e2c75, 0xff9c70),
            (0x226b9e, 0x70ffeb),
            (0xea5a27, 0xffdc72),
        ],
        5 => [
            (0x392075, 0xb888fa),
            (0x423a8b, 0x65ddff),
            (0x225690, 0x4cf4f8),
            (0x7c25a4, 0xff93ee),
        ],
        _ => [
            (0xb53f27, 0xffaf55),
            (0xbc3655, 0xffb687),
            (0x218470, 0x71ffba),
            (0xbc6528, 0xffe6aa),
        ],
    };
    let (a, b) = pairs[if g.chance(0.64) {
        [0, 3, 1, 2, 0, 3][k]
    } else {
        g.below(4)
    }];
    let tip = if k == 3 && id == 1 && g.chance(0.5) {
        0xc674ea
    } else {
        b
    };
    // Corallite lips, zooxanthellae and feeding tentacles do not all
    // share a single pigment, even within one colony.
    match k {
        2 if id != 5 && id != 2 => (rgb(0xe42560).lerp(rgb(a), 0.18), rgb(0xffb4d3)),
        3 if id == 2 || id == 1 => (rgb(0x128057), rgb(0xdd87ee)),
        4 => (
            rgb(a),
            rgb(tip).lerp(rgb(if id == 3 { 0x59ff9d } else { 0xffc137 }), 0.66),
        ),
        5 if id != 5 => (rgb(0xda6517).lerp(rgb(a), 0.12), rgb(0xffec6e)),
        _ => (rgb(a), rgb(tip)),
    }
}
struct Colony<'a> {
    f: &'a Face,
    base: Vec3,
    edge: Vec3,
    count: u32,
    flex: f32,
}
impl Colony<'_> {
    fn radial(&self, a: f32) -> Vec3 {
        self.f.u * a.cos() + self.f.v * a.sin()
    }
    fn dot(&self, m: &mut Mesh, q: Vec3, n: Vec3, c: Vec3, lip: f32) -> u32 {
        let f = self.f;
        let mut u = q;
        // Enforce the reserved radius, particularly on old branch tips
        // exposed to the strongest lateral current.
        let mid = f.n * 0.43;
        u = mid + (u - mid).clamp_length_max(0.74);
        let p = f.p + u * f.scale;
        let age = ramp(0., 0.74, u.dot(f.n)).sqrt();
        let light = lip.clamp(0., 1.);
        let i = polyp(
            m,
            p,
            n,
            c * (0.67 + 0.32 * age + 0.065 * light),
            0.22 * age + 0.76 * light,
            f.glow * (0.035 + 0.58 * light),
        );
        if self.flex > 0. {
            let w = (u.dot(f.n).max(0.) * self.flex).min(0.12);
            m.motion([
                f.p.x,
                f.p.z,
                (w * f.scale).min(0.23) + 0.0002,
                f.glow * (0.034 + 0.60 * light),
            ]);
        }
        i
    }
    // Sample a swept cylinder in a transported frame. The local taper
    // tilts normals along the spine and rounds off white growing tips.
    fn pipe(
        &self,
        m: &mut Mesh,
        sides: u32,
        rows: u32,
        color: Vec3,
        strength: f32,
        curve: impl Fn(f32) -> (Vec3, f32),
    ) {
        let mut x = Vec3::ZERO;
        let mut last = curve(0.);
        let mut next = curve(1. / rows as f32);
        let mut now = last;
        for j in 0..=rows {
            let t = j as f32 / rows as f32;
            let (p, r) = now;
            let v = next.0 - last.0;
            let axis = v.normalize_or(self.f.n);
            let oppose = (last.1 - next.1) / v.length().max(0.0001);
            x = (x - axis * axis.dot(x)).normalize_or(axis.any_orthonormal_vector());
            let z = axis.cross(x);
            let hot = strength * (0.19 * t + 0.79 * ramp(0.58, 1., t));
            let c = color.lerp(self.edge, hot) * (0.83 + t * 0.21);
            let row = m.vtx.len() as u32;
            for k in 0..sides {
                let a = TAU * k as f32 / sides as f32;
                let d = x * a.cos() + z * a.sin();
                let normal = (d + axis * oppose).normalize();
                let h = self.dot(m, p + d * r, normal, c, hot);
                if j > 0 {
                    let w = row + (k + 1) % sides;
                    m.quad(h - sides, w - sides, w, h);
                }
            }
            if j == rows {
                let mut last_row = row;
                if sides >= 5 && r > 0.011 {
                    last_row = m.vtx.len() as u32;
                    for k in 0..sides {
                        let a = TAU * k as f32 / sides as f32;
                        let d = x * a.cos() + z * a.sin();
                        let q = d * 0.69 + axis * 0.72;
                        self.dot(m, p + r * q, q.normalize(), c, hot);
                        let side = (k + 1) % sides;
                        m.quad(row + k, row + side, last_row + side, last_row + k);
                    }
                }
                let top = self.dot(m, p + axis * r * 0.95, axis, c, hot);
                for k in 0..sides {
                    m.tri(last_row + k, last_row + (k + 1) % sides, top);
                }
            }
            last = now;
            now = next;
            if j + 1 < rows {
                next = curve((j + 2) as f32 / rows as f32);
            }
        }
    }
    fn heart(&self, m: &mut Mesh, r: f32, h: f32) {
        let y = self.f.n;
        // Rounded limestone shoulders break into lobes against the face.
        // Exposed spots carry a lighter encrusting cover at their edges.
        let phase = (self.f.p.x + self.f.p.z * 3.1).sin() * TAU;
        let tone = self.f.base.lerp(self.base, 0.57);
        self.pipe(m, 11, 6, tone, 0.21, |t| {
            (
                y * (-0.069 + (h + 0.069) * t),
                r * (0.86 + 0.10 * (5.3 * t).sin() - 0.44 * t * t),
            )
        });
        for i in 0..(7 + (phase.abs() * 0.76) as usize) {
            let a = phase + GOLD * i as f32;
            let t = (a * 3.3).sin();
            let u = self.radial(a);
            let p = y * (-0.097) + u * r * (0.86 + 0.24 * t);
            let b = y * (h * (0.41 + 0.25 * t)) + u * r * 0.61;
            let col = tone.lerp(self.edge, 0.22 + t * 0.15);
            self.pipe(m, 6, 5, col, 0.09, |s| {
                (
                    p.lerp(b, s) + u * (r * 0.32 * s * (1. - s)),
                    r * (0.22 + 0.067 * t + 0.057 * (3.1 * s).sin()),
                )
            });
        }
    }
    fn staghorn(&self, m: &mut Mesh, g: &mut Rng) {
        let y = self.f.n;
        self.heart(m, 0.245, 0.29);
        let n = 5 + 2 * self.count + g.below(4) as u32;
        let phase = g.f32() * TAU;
        for j in 0..n {
            let a = GOLD * j as f32 + phase;
            let d = self.radial(a);
            let v = y.cross(d);
            let age = (j as f32 / n as f32).sqrt();
            let h = (0.83 - 0.32 * age * age) * g.range(0.84, 1.14);
            let w = age * g.range(0.4, 0.61);
            let sway = g.sym() * 0.047;
            let reach = |t: f32| {
                d * (0.073 + w * (1.12 * t - 0.29 * t * t))
                    + y * (0.108 + h * (0.61 * t + 0.39 * t * t))
                    + v * ((5.8 * t).sin() * sway)
            };
            let r = g.range(0.042, 0.058);
            let c = self.base.lerp(self.edge, g.f32() * 0.28);
            self.pipe(m, 5 + self.count, 6 + self.count, c, 0.95, |t| {
                (reach(t), r * (1.20 - 0.41 * t - 0.18 * ramp(0.84, 1., t)))
            });
            for k in 0..(2 + self.count) {
                let f = 0.31 + 0.51 * k as f32 / (1 + self.count) as f32 + g.sym() * 0.061;
                let s = reach(f);
                let t0 = if k % 2 == 0 { 1. } else { -1. };
                let b = (d * g.range(-0.24, 0.99) + v * t0).normalize();
                let arm = g.range(0.083, 0.19);
                let lift = g.range(0.12, 0.29) * (1. - 0.31 * age);
                self.pipe(m, 5 + self.count, 4 + self.count, c, 0.96, |t| {
                    (
                        s + b * (arm * (1.55 * t - 0.55 * t * t))
                            + y * (lift * t * (0.5 + 0.5 * t)),
                        r * (0.78 - 0.15 * t - 0.14 * ramp(0.73, 1., t)),
                    )
                });
            }
        }
    }

    // A gorgonian repeatedly forks near its perimeter. Adjacent veinlets
    // reconnect at different heights to leave irregular windows of water.
    fn fan(&self, m: &mut Mesh, g: &mut Rng) {
        let f = self.f;
        let y = f.n;
        let z = f.v;
        let x = f.u;
        let phase = g.f32() * TAU;
        let arc = g.range(1.17, 1.53);
        let lean = g.sym() * 0.15;
        let height = g.range(0.66, 0.86);
        let width = g.range(0.49, 0.66);
        let rings = 9 + self.count * 2;
        let stem = |u: f32, a: f32| {
            let bend = (5. * u + 3.8 * a + phase).sin();
            let ripple = (a * 15.2 + phase + self.f.p.x * 0.6 + u * 5.).sin();
            let t = arc * a + 0.05 * ripple * u;
            let q = u * (0.925 + 0.048 * bend + 0.039 * ripple);
            y * (0.14 + height * q * (0.33 + 0.67 * t.cos()))
                + x * (width * q * t.sin() + lean * u)
                + z * ((0.026 * ripple + 0.102 * bend) * u)
        };
        self.heart(m, 0.11, 0.19);
        let mut old = 1;
        for j in 1..=rings {
            let t = j as f32 / rings as f32;
            let count = 3 + ((17. + 6. * self.count as f32) * t).round() as u32;
            let r = 0.028 * (1. - t).powf(1.36) + 0.0056;
            for k in 0..=count {
                let a = 2. * k as f32 / count as f32 - 1.;
                let parent = 2. * (old as f32 * k as f32 / count as f32).round() / old as f32 - 1.;
                let b = stem(t - 1. / rings as f32, parent);
                let e = stem(t, a);
                let c = self.base.lerp(self.edge, t * t * 0.67 + g.f32() * 0.18);
                let jog = x * (0.012 * g.sym()) + y * g.sym() * 0.016;
                self.pipe(m, 4, 3, c, t * t * 0.8, |s| {
                    (
                        b.lerp(e, s) + jog * (4. * s * (1. - s)),
                        r * (1.18 - 0.21 * s),
                    )
                });
                if k > 0 && j > 1 && g.chance(0.81) {
                    let bridge = stem(t, a - 2. / count as f32);
                    let dip = y * g.range(0.015, 0.048);
                    self.pipe(m, 4, 2, c * 0.97, 0.18, |s| {
                        (e.lerp(bridge, s) - dip * (4. * s * (1. - s)), r * 0.55)
                    });
                }
                if j + 1 >= rings || (j > 3 && g.chance(0.56)) {
                    let dir = (e - b).normalize_or(y);
                    let bend = (z * g.sym() + x * g.sym()) * 0.018;
                    self.pipe(m, 4, 2, c, 0.89, |s| {
                        (
                            e + dir * (0.038 * s) + bend * s * s,
                            0.009 * (1. - 0.56 * s),
                        )
                    });
                }
            }
            old = count;
        }
    }
    // Each polyp carries a short crown of pinnules. The backbone, side
    // forks and polyp crowns flex from a single submerged holdfast.
    fn tree(&self, m: &mut Mesh, g: &mut Rng) {
        let n = self.f.n;
        self.heart(m, 0.12, 0.36);
        let branches = 5 + 2 * self.count;
        for j in 0..branches {
            let a = GOLD * j as f32 + g.sym() * 0.23;
            let d = self.radial(a);
            let v = n.cross(d);
            let height = g.range(0.29, 0.46);
            let rise = 0.174 + 0.37 * j as f32 / branches as f32;
            let width = (0.40 - 0.24 * j as f32 / branches as f32) * g.range(0.8, 1.12);
            let shift = g.sym() * 0.092;
            let reach = |t: f32| {
                n * (rise * 0.51 + height * (0.44 * t + 0.56 * t * t))
                    + d * width * (1.49 * t - 0.49 * t * t)
                    + v * shift * (4. * t).sin()
            };
            let c = self.base.lerp(self.edge, g.range(0.04, 0.27));
            self.pipe(m, 6, 6, c, 0.48, |t| (reach(t), 0.068 - 0.039 * t));
            for index in 0..3 + self.count {
                let a = GOLD * index as f32;
                let outward = d * a.cos() + v * a.sin();
                let p = reach(0.41 + 0.57 * index as f32 / (2 + self.count) as f32);
                let end = p + outward * g.range(0.068, 0.147) + n * g.range(0.09, 0.18);
                self.pipe(m, 5, 4, c, 0.62, |t| {
                    (
                        p.lerp(end, t) + outward * (0.13 * t * (1. - t)),
                        0.033 - 0.016 * t,
                    )
                });
                // A dense, open spray. Thin blades form real silhouettes
                // even as the crown is viewed edge-on.
                let phase = g.f32() * TAU;
                let tint = c.lerp(self.edge, g.range(0.24, 0.68));
                for k in 0..(5 + 2 * self.count) {
                    let angle = GOLD * k as f32 + phase;
                    let u = self.radial(angle);
                    let side = n.cross(u);
                    let strand = u * g.range(0.037, 0.086) + n * g.range(-0.014, 0.078);
                    let q = end + strand;
                    self.pipe(m, 4, 2, tint, 0.91, |s| (end.lerp(q, s), 0.014 - 0.006 * s));
                    let offset = g.sym() * 0.39;
                    for l in 0..4 {
                        let a = l as f32 * 1.571 + offset;
                        let tangent = side * a.cos() + n * a.sin();
                        let normal = u.cross(tangent).normalize_or(n);
                        let p = q + (0.022 * tangent + 0.041 * strand.normalize_or(n));
                        let first = self.dot(m, q - side * 0.008, normal, tint, 0.38);
                        self.dot(m, q + side * 0.008, normal, tint, 0.38);
                        self.dot(m, p, normal, self.edge, 0.91);
                        m.tri(first, first + 1, first + 2);
                    }
                }
            }
        }
    }
    fn bubbles(&self, m: &mut Mesh, g: &mut Rng) {
        let n = self.f.n;
        self.heart(m, 0.28, 0.21);
        let count = 27 + 14 * self.count + g.below(15) as u32;
        let current = self.radial(g.f32() * TAU) * 0.132;
        let bulb = g.chance(0.47);
        for j in 0..count {
            let a = GOLD * j as f32 + g.sym() * 0.092;
            let r = (j as f32 / count as f32).sqrt();
            let d = self.radial(a);
            let v = n.cross(d);
            let stalk = n * g.range(0.067, 0.17) + d * (0.21 * r);
            let height = g.range(0.54, 0.78) * (1. - 0.34 * r * r) * if bulb { 0.86 } else { 1. };
            let curl = g.sym() * 0.160;
            let reach = g.range(0.225, 0.376);
            let c = self.base.lerp(self.edge, g.range(0.04, 0.27));
            let gauge = g.range(0.018, 0.038);
            let h = if bulb { 0.89 } else { 0.01 };
            let s = g.range(0., 0.68);
            self.pipe(m, 5 + self.count, 11 + self.count, c, 0.93, |t| {
                let w = (4.2 * t + s).sin();
                let arm =
                    d * (reach * r * t) + v * (w * curl * t) + current * t * t + n * (height * t);
                let r = gauge
                    * (1. - 0.36 * t + h * ramp(0.61, 0.85, t)
                        - (0.52 + h * 0.04) * ramp(0.9, 1., t));
                (stalk + arm, r)
            });
        }
    }

    // Plump fleshy discs around a sunken mouth. The alternating septa
    // continue up into a scalloped outer wall and down to a darker centre.
    fn cups(&self, m: &mut Mesh, g: &mut Rng, sun: bool) {
        let y = self.f.n;
        let petals = 4 + g.below(4);
        self.heart(m, 0.318, 0.284);
        let phi = g.f32() * TAU;
        for j in 0..=petals {
            let a = phi + j as f32 * TAU / petals as f32;
            let d = self.radial(a);
            let z = y.cross(d);
            let center = j == petals;
            let axis = if center {
                y
            } else {
                (y + d * g.range(0.45, 0.97)).normalize()
            };
            let x = z.cross(axis);
            let r =
                if center { 0.192 } else { g.range(0.142, 0.181) } * if sun { 0.72 } else { 1. };
            let p = if center {
                y * 0.215
            } else {
                d * 0.244 + y * 0.157
            };
            let lips = g.range(0.68, 0.98);
            let cycles = 8 + g.below(5);
            let count = cycles * (3 + self.count as usize);
            let glow = self.base.lerp(self.edge, lips);
            let face = if sun {
                self.edge
            } else {
                self.base.lerp(rgb(0x137549), 0.37)
            };
            let start = m.vtx.len() as u32;
            let rows = [
                (0.39, -0.84, 0.13),
                (0.72, 0.05, 0.14),
                (0.938, 0.57, 0.32),
                (1., 1.11, 0.48),
                (0.87, 1.45, 0.77),
                (0.63, 1.49, 0.88),
                (0.37, 1.09, 0.24),
                (0.15, 1.06, 0.72),
                (0.066, 1.02, 0.14),
                (0.003, 0.76, 0.0),
            ];
            for (j, &(rho, t, w)) in rows.iter().enumerate() {
                let c = if j >= 6 {
                    face.lerp(self.edge, w)
                } else {
                    self.base.lerp(glow, w)
                };
                let current = m.vtx.len() as u32;
                for k in 0..count {
                    let a = TAU * k as f32 / count as f32;
                    let dir = x * a.cos() + z * a.sin();
                    let s = (a * cycles as f32 + phi).sin();
                    let bulge = 0.066 * (a * 4. + phi).cos() + 0.074 * s;
                    let offset = if j > 6 { 0.51 } else { 1. };
                    let q = p + r
                        * (axis * (t + 0.88 * bulge * offset) + dir * rho * (1. + 0.68 * bulge));
                    let (before, after) =
                        (rows[j.saturating_sub(1)], rows[(j + 1).min(rows.len() - 1)]);
                    let normal = (dir * (after.1 - before.1) - axis * (after.0 - before.0)
                        + 0.122 * axis.cross(dir) * (a * cycles as f32 + phi).cos())
                    .normalize_or(axis);
                    let light = (0.9 + 0.17 * s) * if j > 7 { 0.32 } else { 1. };
                    let idx = self.dot(m, q, normal, c * light, w * 0.78);
                    if current > start {
                        let next = current + ((k + 1) % count) as u32;
                        m.quad(idx - count as u32, next - count as u32, next, idx);
                    }
                }
            }
            let arms = if sun {
                11 + self.count * 3
            } else {
                cycles as u32
            };
            let stalk = p + axis * r * 1.29;
            for k in 0..arms {
                let a = TAU * k as f32 / arms as f32;
                let dir = x * a.cos() + z * a.sin();
                let q = stalk + dir * (r * 0.81);
                let h = if sun {
                    g.range(0.139, 0.239)
                } else {
                    g.range(0.021, 0.04)
                };
                let width = if sun { 0.013 } else { 0.009 };
                let curve = axis.cross(dir) * g.sym() * 0.26;
                let age = if sun { 1.17 } else { 0.5 };
                self.pipe(
                    m,
                    if sun { 5 } else { 3 },
                    if sun { 5 } else { 2 },
                    glow,
                    0.86,
                    |t| {
                        (
                            q + h
                                * (age * dir * t * (1.1 - 0.33 * t)
                                    + axis * t
                                    + curve * (5.1 * t).sin()),
                            width * (1. - 0.86 * t),
                        )
                    },
                );
            }
        }
    }
}
pub(super) fn species(id: usize, trait_roll: f32, g: &mut Rng) -> usize {
    // Local currents carry a short run of siblings. Other morphs remain
    // possible in each habitat, even with very little room to settle.
    let rows = [
        [1, 2, 1, 4, 5, 3, 0, 2],
        [3, 4, 0, 0, 5, 2, 4, 3],
        [1, 5, 4, 3, 1, 2, 5, 3],
        [5, 1, 2, 4, 5, 0, 1, 4],
        [0, 2, 3, 4, 1, 0, 0, 1],
        [1, 2, 5, 3, 2, 1, 4, 3],
        [4, 3, 5, 0, 1, 4, 2, 1],
    ];
    if g.chance(0.27) {
        g.below(6)
    } else {
        rows[id][(trait_roll.rem_euclid(1.) * 8.) as usize % 8]
    }
}
pub(super) fn plant(m: &mut Mesh, f: &Face, id: usize, k: usize, g: &mut Rng) {
    let (a, b) = pigment(id, k, g);
    let c = Colony {
        f,
        base: a.lerp(f.base, 0.15 + g.f32() * 0.15),
        edge: b.lerp(f.edge, 0.082),
        count: if f.scale > 1.36 {
            2
        } else {
            u32::from(f.scale > 0.81)
        },
        flex: [0., 0.047, 0.084, 0.14, 0.0, 0.08][k],
    };
    let start = m.vtx.len();
    match k {
        0 => c.staghorn(m, g),
        1 => c.fan(m, g),
        2 => c.tree(m, g),
        3 => c.bubbles(m, g),
        _ => c.cups(m, g, k == 5),
    }
    // Exact binary fractions keep the morphology tag stable under
    // interpolation. Reserve 9 + 16/256 for the broader reef shelves.
    for v in &mut m.vtx[start..] {
        if v.mat == 9. {
            v.mat += (k + 1) as f32 / 256.;
        }
    }
}
// Publish only accepted colonies. Rejected candidates are rolled back by
// the parent, along with their geometry and clearance records.
pub(super) fn publish(m: &mut Mesh, f: &Face, id: usize, k: usize) {
    if f.scale < 0.60 {
        return;
    }
    m.features.push((f.p, f.n, f.scale, 32 + k));
    // The planar fan is nearly invisible in profile. Its second record
    // carries the horizontal branch tangent for the wildlife camera.
    if k == 1 {
        m.features.push((f.p, f.u, f.scale, 38));
    }
    if std::env::var_os("MOONVEIL_CORAL_LOG").is_some() {
        let p = f.p;
        let n = f.n;
        let u = f.u;
        eprintln!(
            "Coral {id} {k} {} {} {} {} {} {} {} {} {} {}",
            p.x, p.y, p.z, n.x, n.y, n.z, f.scale, u.x, u.y, u.z
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_morph_stays_within_its_motion_reservation() {
        let mut g = Rng::new(9182);
        for id in 0..7 {
            for k in 0..6 {
                for scale in [0.29, 0.74, 1.15, 2.26, 4.82] {
                    let n = vec3(g.sym(), g.sym(), g.sym()).normalize();
                    let p = vec3(-602., -63., 927.);
                    let u = n.any_orthonormal_vector();
                    let f = Face {
                        p,
                        n,
                        u,
                        v: n.cross(u),
                        scale,
                        base: Vec3::ONE,
                        edge: Vec3::ONE,
                        glow: 0.76,
                    };
                    let mut m = Mesh::default();
                    plant(&mut m, &f, id, k, &mut g);
                    publish(&mut m, &f, id, k);
                    if scale < 0.6 {
                        assert!(m.features.is_empty());
                    } else {
                        assert_eq!(m.features[0], (p, n, scale, 32 + k));
                        if k == 1 {
                            assert_eq!(m.features[1], (p, u, scale, 38));
                            assert!(n.cross(u).is_normalized());
                        }
                    }
                    assert!(m.vtx.len() > 160);
                    assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
                    for v in m.vtx {
                        let point = Vec3::from(v.p);
                        assert!(Vec3::from(v.n).is_normalized());
                        assert!(Vec3::from(v.col).is_finite());
                        let reach = point.distance(p + n * scale * 0.43) + v.motion[2];
                        assert!(reach < scale * 0.88 + 0.001, "{id} {k} {scale} {reach}");
                    }
                }
            }
        }
    }
}
