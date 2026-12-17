//! Closed terrain solids. The rendered stones and the contact triangles share
//! vertices, including the two floors above and below the coastal tunnels.
use super::super::atoll::{islands, Island};
use super::*;
#[path = "karst.rs"]
mod passages;
const IVORY: Vec3 = Vec3::new(0.79, 0.69, 0.48);
const COPPER: Vec3 = Vec3::new(0.28, 0.48, 0.39);
const SHALE: Vec3 = Vec3::new(0.36, 0.31, 0.26);
impl Field {
    fn tunnel(&mut self, m: Island, start: f32, end: f32) {
        let base = self.v.len() as u32;
        let rows = ((end - start) * 4.).ceil() as u32;
        let cols = 52;
        let stride = cols + 1;
        let layer = (rows + 1) * stride;
        for lower in [false, true] {
            for i in 0..=rows {
                let t = i as f32 / rows as f32;
                for j in 0..=cols {
                    let s = 2. * j as f32 / cols as f32 - 1.;
                    let lip = (1. - (t * (1. - t) * 15.).min(1.)).powi(2);
                    let h = s * 4.7 + m.phase + start;
                    let rim = if t < 0.5 { -1. } else { 1. };
                    let flare = lip
                        * rim
                        * (0.75 * s * s + 0.78 * (h * 2.7).cos() + 0.43 * (h * 4.9).sin());
                    let u = start
                        + (end - start) * t
                        + flare * 0.63
                        + lip * (0.83 * h.sin() + 0.25 * (h * 3.).sin() + 0.17 * (h * 6.).cos());
                    let w = if self.geo.generator >= 7 {
                        crate::island::karst::flooded_width(m, u)
                    } else {
                        m.width(u)
                    };
                    let side = s * (w + 2.4);
                    let v = m.stream(u) + side;
                    let grain = noise(u, v, 1.85, self.geo.salt) + 0.36 * noise(u, v, 0.52, 171);
                    let fluting =
                        (0.74 * u + 2. * v).cos() * 0.21 + 0.13 * (2.1 * u - v * 3.8).sin();
                    let sag = (side / w).abs().min(1.).powi(3);
                    let vault = if self.geo.generator >= 7 {
                        -1.41
                    } else if start > 0. {
                        2.35
                    } else {
                        -2.05
                    };
                    let low = vault - 3.1 * sag + 0.51 * (0.59 * u).cos() + grain * 0.57 + fluting
                        - 0.49 * lip;
                    let high = 5.7
                        + 2.05 * (0.22 * u + m.phase).sin()
                        + 1.23 * grain
                        + fluting
                        + 1.94 * s * s
                        - lip * 1.71;
                    let y = if lower { low } else { high.max(low + 1.23) };
                    let color = if lower {
                        vec3(0.41, 0.46, 0.39)
                    } else {
                        vec3(0.46, 0.48, 0.35)
                    };
                    self.push(
                        m.point(u, v, y),
                        color * (0.96 + 0.18 * grain),
                        ROCK,
                        if lower { 0.57 + 0.29 * lip } else { 0.94 },
                    );
                }
            }
        }
        // +v crossed with +u faces the sky. Close the skirts at both
        // mouths as well as the edges buried in each flank.
        for i in 0..rows {
            for j in 0..cols {
                let a = base + i * stride + j;
                let b = a + stride;
                let h = layer;
                self.quad(a, a + 1, b + 1, b);
                self.quad(a + h, b + h, b + h + 1, a + h + 1);
                // Both end walls are meshed in separate rings below.
                if j == 0 {
                    self.quad(a, b, b + h, a + h);
                }
                if j + 1 == cols {
                    self.quad(a + 1, a + h + 1, b + h + 1, b + 1);
                }
            }
        }
        // Wrap the exposed lips with ledges. Reuse the exact top/bottom
        // rings so divers and hikers contact the same watertight solid.
        for far in [false, true] {
            let first = if far { base + rows * stride } else { base };
            let outward = if far { m.a } else { -m.a };
            let mut edge: Vec<u32> = (first..first + stride).collect();
            for row in 1..=18 {
                let t = row as f32 / 18.;
                let mut next = Vec::with_capacity(stride as usize);
                for j in 0..=cols {
                    let a = first + j;
                    if row == 18 {
                        next.push(a + layer);
                        continue;
                    }
                    let p = self.v[a as usize].p.lerp(self.v[(a + layer) as usize].p, t);
                    let v = m.local(p).1;
                    let stratum = p.y + 0.34 * (v * 1.39).sin() + 0.11 * v;
                    let seam = (stratum * 3.64).sin();
                    let fold = 0.58 * noise(v, stratum, 1.4, self.geo.salt)
                        + 0.22 * noise(v, stratum, 0.56, 902);
                    let drop =
                        (t * std::f32::consts::PI).sin() * ramp(0., 5., j.min(cols - j) as f32);
                    let q =
                        p + outward * drop * (0.63 + fold + 0.21 * seam + 0.35 * (v * 0.94).cos());
                    let wet = ramp(2.1, -1., p.y);
                    let rock = vec3(0.55, 0.49, 0.36).lerp(vec3(0.27, 0.32, 0.29), wet);
                    let stain = rock.lerp(
                        vec3(0.17, 0.34, 0.11),
                        ramp(0.2, 1.2, fold + 0.49 - t) * 0.91,
                    );
                    next.push(self.v.len() as u32);
                    self.push(
                        q,
                        stain * (0.85 + 0.30 * fold + 0.11 * seam),
                        ROCK,
                        0.93 - 0.37 * t + 0.12 * seam,
                    );
                }
                for j in 0..cols as usize {
                    let (x, y, z, w) = (edge[j], next[j], next[j + 1], edge[j + 1]);
                    if far {
                        self.quad(x, w, z, y)
                    } else {
                        self.quad(x, y, z, w)
                    }
                }
                edge = next;
            }
        }
        self.finish(base);
    }
    // The flooded channel gets a second, completely submerged roof. On
    // breached islands the sea can still flow over the backs of the arches.
    // Join the outside skin to the inside along all four boundaries.
    fn submarine(&mut self, m: Island, west: bool) {
        let base = self.v.len() as u32;
        let (rows, cols) = (117_u32, 56_u32);
        let stride = cols + 1;
        let layer = (rows + 1) * stride;
        let sea = if west { -1. } else { 1. };
        for outside in [true, false] {
            for i in 0..=rows {
                let t = i as f32 / rows as f32;
                let root = if west {
                    -53. + 31. * t
                } else {
                    18.2 + 34.2 * t
                };
                let lip = 1. - (t * (1. - t) * 11.).min(1.);
                for j in 0..=cols {
                    let a = 2. * j as f32 / cols as f32 - 1.;
                    let p = 6. * a + m.phase + sea;
                    let u = root + lip * (0.47 * p.cos() + 0.29 * (p * 3.).sin() + a * 0.49);
                    let tide =
                        0.46 * (u * 0.34 + m.phase).sin() + 0.59 * (u * 0.61 - p * 0.13).cos();
                    let span = if west { 5.12 } else { 5.68 };
                    let bay = karst::side_bay(m, u, a);
                    let width = span + tide * 0.93 + 0.49 * (u * 0.19 + sea).sin() + bay;
                    let flute =
                        0.71 * (a * 18. + u * 0.48).cos() + 0.19 * (a * 31. - u * 1.3).sin();
                    let mut reach = width + if outside { 1.38 } else { 0. } + flute * 0.17;
                    if m.cave != 0 {
                        // Terminate both skins inside the bank, before a
                        // roof ray cast in a dry room could hit an extension
                        // of the lower ceiling buried beneath its floor.
                        let bank = 10.45 - a.signum() * m.stream(u);
                        reach = reach.min(bank - if outside { 0. } else { 1.38 });
                    }
                    let side = a * reach;
                    let v = m.stream(u) + side;
                    let grain = noise(u, v, 1.41, self.geo.salt) + 0.38 * noise(u, v, 0.55, 54);
                    let sag = a.abs().powf(3.75);
                    let relief = flute * 0.29 + 0.4 * grain + tide * 0.21;
                    let low = if west {
                        -2.04 + relief * 0.68
                    } else {
                        -0.91 + relief * 0.138
                    };
                    let crown = if outside {
                        if west {
                            -0.94 + 0.25 * relief
                        } else {
                            -0.655 + 0.062 * relief
                        }
                    } else {
                        low
                    };
                    let mut y = crown - (13.7 + relief) * sag;
                    if m.cave != 0 && !west {
                        // A side chamber may extend below a stair. Lower both
                        // faces together to keep the walking-to-swimming
                        // threshold below the last step on the dry approach.
                        y -= 1.59 * ramp(4.94, 6.41, v.abs());
                    }
                    if m.cave != 0 && !outside {
                        // Erosion left a waist of rock in the enlarged bay.
                        // It reaches the bed but has swimmable space on both
                        // sides. The centre channel and the other bank remain
                        // clear. The underside is a heightfield, so this is
                        // part of the collision mesh rather than a prop.
                        let (pivot, hand) = karst::reef(m, west);
                        let plan = m.cave & 7;
                        let col = side * hand;
                        let slim = if plan == 1 {
                            0.88
                        } else if plan == 4 {
                            1.84
                        } else {
                            1.26
                        };
                        let throat = (col - 3.24 - 0.18 * flute).abs();
                        let dist = (u - pivot).abs();
                        let arch = if plan == 5 || plan == 3 {
                            (dist - 2.28).abs()
                        } else {
                            dist
                        };
                        let flared = (throat / 1.33).hypot(arch / slim);
                        let pier = ramp(1.83, 0.48, flared) * ramp(0.65, 2.72, bay);
                        let pockets = (0.5 + 0.5 * (u * 0.69 + flute + m.phase).sin())
                            * ramp(1.46, 3.41, col.abs());
                        y -= pier * 12.3 + 1.4 * pockets;
                    }
                    let ink = if west {
                        vec3(0.24, 0.26, 0.34)
                    } else {
                        vec3(0.43, 0.39, 0.33)
                    };
                    let c = ink * (0.94 + grain * 0.34 + flute * 0.09);
                    self.push(
                        m.point(u, v, y),
                        c,
                        ROCK,
                        if outside { 0.89 } else { 0.59 + 0.19 * lip },
                    );
                }
            }
        }
        for i in 0..rows {
            for j in 0..cols {
                let a = base + i * stride + j;
                let b = a + stride;
                let c = a + layer;
                let d = b + layer;
                self.quad(a, a + 1, b + 1, b);
                self.quad(c, d, d + 1, c + 1);
                if j == 0 {
                    self.quad(a, b, d, c);
                }
                if j + 1 == cols {
                    self.quad(a + 1, c + 1, d + 1, b + 1);
                }
                if i == 0 {
                    self.quad(a, c, c + 1, a + 1);
                }
                if i + 1 == rows {
                    self.quad(b, b + 1, d + 1, d);
                }
            }
        }
        self.finish(base);
    }
    pub(super) fn island_roofs(&mut self) {
        for m in crate::island::atoll::islands_for(self.geo.seed, self.geo.generator) {
            if m.cave != 0 {
                let (x, v) = karst::transept(m);
                let (east, pe) = karst::reef(m, false);
                let (west, pw) = karst::reef(m, true);
                eprintln!("Cave layout island {} {} | chamber ({x:.1}, {v:.1}) | reef {east:.1} side {pe:.0}, blackwater {west:.1} side {pw:.0}",m.id,karst::layout(m));
            }
            if self.geo.generator >= 7 {
                self.galleries(m);
                if self.geo.generator >= 10 {
                    self.submarine(m, true);
                    self.submarine(m, false);
                }
                if self.geo.generator < 9 {
                    self.tunnel(m, -m.rim + 0.5, -18.);
                }
            } else {
                let vent = 34. + 3. * m.phase.cos();
                self.tunnel(m, 18.5, vent - 2.5);
                self.tunnel(m, vent + 2.5, m.rim + 1.);
                self.tunnel(m, -m.rim + 0.5, -18.);
            }
            // The diving quay extends past the shallows, with room to
            // swim under the lip. Its upper face is a walkable surface.
            for k in 0..11 {
                let v = 14.4 + 1.24 * k as f32;
                for j in -1..=1 {
                    self.ashlar(
                        m.point(j as f32 * 1.22, v, 2.22),
                        m.a,
                        Vec3::Y,
                        vec3(1.221, 0.56, 1.244),
                        if j == 0 {
                            IVORY
                        } else {
                            SHALE.lerp(IVORY, 0.57)
                        },
                    );
                }
            }
            for v in [15.1, 19.9, 24.7] {
                for u in [-1.15, 1.15] {
                    let p = m.point(u, v, 0.);
                    let bed = self.sample(p.x, p.z, self.ground_end);
                    if bed < 2. {
                        self.ashlar(
                            p.with_y((1.7 + bed) * 0.5),
                            m.a,
                            Vec3::Y,
                            vec3(0.71, 2.35 - bed, 0.92),
                            SHALE,
                        );
                    }
                }
            }
        }
    }
    // Tapered bevels retain a narrow shadow seam on each weathered block.
    // x and y are unit axes, x cross y is the local depth axis.
    pub(super) fn ashlar(&mut self, p: Vec3, x: Vec3, y: Vec3, size: Vec3, col: Vec3) {
        let z = x.cross(y);
        let [w, h, d] = (size * 0.5).to_array();
        let bevel = 0.058f32.min(w.min(h).min(d) * 0.23);
        let old = self.v.len() as u32;
        let salt = noise(p.x + p.y, p.z, 0.81, self.geo.salt);
        let tone = col * (0.93 + 0.16 * salt);
        for (dy, b) in [(-h, bevel), (-h + bevel, 0.), (h - bevel, 0.), (h, bevel)] {
            let (a, c) = (w - b, d - b);
            for (i, (u, v)) in [
                (-a + bevel, -c),
                (a - bevel, -c),
                (a, -c + bevel),
                (a, c - bevel),
                (a - bevel, c),
                (-a + bevel, c),
                (-a, c - bevel),
                (-a, -c + bevel),
            ]
            .into_iter()
            .enumerate()
            {
                let q = p + x * u + y * dy + z * v;
                let moss = ramp(
                    0.06,
                    0.72,
                    noise(q.x + q.y, q.z, 1.8, 42) + 0.14 * salt + 0.13 * dy,
                );
                let base = tone.lerp(vec3(0.25, 0.35, 0.15), moss * 0.74);
                self.push(
                    q,
                    base,
                    ROCK,
                    if dy < 0. {
                        0.72 + (i % 2) as f32 * 0.07
                    } else {
                        1.
                    },
                );
            }
        }
        for i in 0..8 {
            let a = old + i;
            let b = old + (i + 1) % 8;
            for k in [0, 8, 16] {
                self.quad(a + k, a + k + 8, b + k + 8, b + k);
            }
            if i > 0 && i < 7 {
                self.face(old, a, b);
                self.face(old + 24, b + 24, a + 24);
            }
        }
        self.finish(old);
        // Keep cut faces crisp. The bevels are narrow enough that
        // unweighted smooth normals make long lintels look inflated.
        for k in 0..32 {
            let point = &mut self.v[old as usize + k];
            point.n = if k < 8 {
                -y
            } else if k >= 24 {
                y
            } else {
                match k % 8 {
                    0 | 1 => -z,
                    2 | 3 => x,
                    4 | 5 => z,
                    _ => -x,
                }
            };
        }
    }
    pub(super) fn drum(&mut self, p: Vec3, h: f32, r: f32, taper: f32, shade: Vec3) {
        let base = self.v.len() as u32;
        let count = 48;
        for (v, s) in [(0., 0.91), (0.075, 1.), (0.925, taper), (1., 0.9 * taper)] {
            for k in 0..count {
                let (z, x) = (TAU * k as f32 / count as f32).sin_cos();
                let flute = if k % 4 == 2 { 0.89 } else { 1. };
                let point = p + vec3(r * x * s * flute, h * v, r * z * s * flute);
                let wash = noise(point.x + point.y, point.z, 1.7, self.geo.salt);
                self.push(
                    point,
                    shade * (0.93 + 0.2 * wash),
                    ROCK,
                    flute * (0.73 + v * 0.27),
                );
            }
        }
        for k in 0..count {
            let a = base + k;
            let b = base + (k + 1) % count;
            for j in 0..3 {
                let i = j * count;
                self.quad(a + i, a + i + count, b + i + count, b + i);
            }
            if k > 0 && k + 1 < count {
                self.face(base, a, b);
                self.face(base + 3 * count, b + 3 * count, a + 3 * count);
            }
        }
        self.finish(base);
    }
    fn column(&mut self, p: Vec3, m: Island, n: usize, stone: Vec3) {
        if self.overlaps_town(p, Vec3::splat(1.1)) {
            return;
        }
        let y = Vec3::Y;
        self.ashlar(p - y * 0.48, m.a, y, vec3(1.39, 1.36, 1.39), SHALE);
        self.drum(p + y * 0.19, 0.19, 0.75, 0.93, stone);
        self.drum(p + y * 0.38, 0.13, 0.59, 0.95, COPPER);
        for j in 0..n {
            self.drum(
                p + y * (0.51 + j as f32 * 0.69),
                0.69,
                0.49 - j as f32 * 0.019,
                0.98,
                stone,
            );
        }
        if n == 6 {
            self.drum(p + y * 4.65, 0.25, 0.39, 1.59, stone);
            self.ashlar(p + y * 5.01, m.a, y, vec3(1.32, 0.24, 1.32), stone);
            self.ashlar(p + y * 5.17, m.a, y, vec3(1.47, 0.12, 1.47), COPPER);
        }
    }
    fn arcade(&mut self, m: Island, v: f32, base: f32) {
        // The five piers extend from -7.8 to +13 along the island axis.
        // Reject the whole arcade so no arch survives without its supports.
        let half = m.a.abs() * 11.9 + m.b.abs() * 1.5;
        if self.overlaps_town(m.point(2.6, v, base), half) {
            return;
        }
        let y = Vec3::Y;
        for k in -2..=2 {
            let p = m.point((k as f32 + 0.5) * 5.2, v, base);
            let n = if k == 2 { 3 } else { 7 };
            self.ashlar(p - y * 0.58, m.a, y, vec3(1.73, 1.91, 2.), SHALE);
            for row in 0..n {
                let width = 1.36 - 0.052 * row as f32;
                self.ashlar(
                    p + y * (0.6 + row as f32 * 0.47),
                    m.a,
                    y,
                    vec3(width, 0.47, 1.54),
                    IVORY,
                );
            }
            if n == 7 {
                self.ashlar(p + y * 3.77, m.a, y, vec3(1.59, 0.32, 1.89), SHALE);
            }
        }
        for bay in -2..=1 {
            let center = m.point((bay as f32 + 1.) * 5.2, v, base + 3.88);
            for k in 0..17 {
                if bay == 1 && k < 14 {
                    continue;
                }
                let a = (k as f32 + 0.5) * TAU / 34.;
                let up = m.a * a.cos() + y * a.sin();
                let along = m.a * a.sin() - y * a.cos();
                let cap = k == 8;
                self.ashlar(
                    center + up * 2.33,
                    along,
                    up,
                    vec3(
                        0.448,
                        if cap { 0.95 } else { 0.65 },
                        if cap { 1.91 } else { 1.51 },
                    ),
                    if cap { COPPER } else { IVORY },
                );
            }
        }
    }
    pub(super) fn sanctuaries(&mut self) {
        for m in crate::island::atoll::islands_for(self.geo.seed, self.geo.generator) {
            let y = Vec3::Y;
            let mut r = Rng::new(world_key(m));
            // A processional way points straight down the diving pier.
            if m.id == 0 {
                self.arcade(m, 31., 2.48);
            } else if !self.overlaps_town(m.point(0., 31., 0.), m.a.abs() * 8. + m.b.abs() * 2.8) {
                for sign in [-1., 1.] {
                    for row in 0..14 {
                        let k = row as f32;
                        let w = 4.98 - k * 0.142;
                        for half in [-1., 1.] {
                            let p = m.point(sign * (4.92 + half * w * 0.25), 31., 2.1 + 0.57 * k);
                            self.ashlar(
                                p,
                                m.a,
                                y,
                                vec3(w * 0.5, 0.57, 4.41 - 0.125 * k),
                                if row % 5 == 4 { COPPER } else { IVORY },
                            );
                        }
                    }
                    self.ashlar(
                        m.point(sign * 4.92, 31., 10.),
                        m.a,
                        y,
                        vec3(3.72, 0.56, 3.24),
                        IVORY,
                    );
                }
                self.ashlar(
                    m.point(0., 31., 8.33),
                    m.a,
                    y,
                    vec3(7.21, 0.92, 1.88),
                    SHALE,
                );
                self.ashlar(
                    m.point(0., 31., 8.85),
                    m.a,
                    y,
                    vec3(7.53, 0.23, 2.03),
                    COPPER,
                );
            }
            for sign in [-1., 1.] {
                for k in 0..4 {
                    let p = m.point(sign * 3.9, 23.5 + 1.85 * k as f32, 2.29);
                    self.column(
                        p,
                        m,
                        if k == 0 {
                            6
                        } else {
                            1 + (r.next_u64() % 6) as usize
                        },
                        IVORY,
                    );
                }
            }
            // The opposite shore has either a round sanctuary with missing
            // roof sectors, or a broken viaduct leading down to the basin.
            if m.id == 0 {
                let omit = self.overlaps_town(m.point(0., -31., 0.), Vec3::splat(7.5));
                let mut prev = None;
                for k in 0..14 {
                    let a = (k as f32 + 0.5) * TAU / 14.;
                    let p = m.point(5.9 * a.sin(), -31. + 5.9 * a.cos(), 2.);
                    let n = if matches!(k, 2 | 3 | 7 | 11) {
                        (1 + r.next_u64() % 3) as usize
                    } else {
                        6
                    };
                    if omit {
                        continue;
                    }
                    self.column(p, m, n, IVORY);
                    if let Some(q) = prev {
                        if n == 6 {
                            let span: Vec3 = p - q;
                            let center = (p + q) * 0.5;
                            for (height, h, d, color) in [
                                (5.53, 0.62, 1.15, IVORY),
                                (5.93, 0.19, 1.48, SHALE),
                                (6.12, 0.21, 1.61, IVORY),
                            ] {
                                self.ashlar(
                                    center + y * height,
                                    span.normalize(),
                                    y,
                                    vec3(span.length() + 0.12, h, d),
                                    color,
                                );
                            }
                        }
                    }
                    prev = (n == 6).then_some(p);
                }
            } else {
                self.arcade(m, -31., 1.8);
            }
            // A flooded peristyle, partly buried in the slope of the pool.
            for i in -3..=3 {
                for v in [-5.8, -1.3] {
                    if i == 0 || r.chance(0.22) {
                        continue;
                    }
                    let p = m.point(i as f32 * 2.6, v, 0.);
                    let floor = self.sample(p.x, p.z, self.ground_end);
                    self.column(
                        p.with_y(floor + 0.04),
                        m,
                        (2 + r.next_u64() % 5) as usize,
                        COPPER.lerp(IVORY, 0.63),
                    );
                }
            }
        }
    }
}
fn world_key(m: Island) -> u64 {
    key(m.seed, 0x50414c414345, m.id as i32, 0, 0)
}
