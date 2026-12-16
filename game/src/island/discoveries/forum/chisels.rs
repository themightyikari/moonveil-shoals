use super::*;

impl Atelier<'_> {
    pub(super) fn v(&mut self, p: Vec3, n: Vec3, c: Vec3, k: f32) -> u32 {
        let mut col = c;
        if k == MARBLE {
            let patina = (p.dot(vec3(0.72, 1.31, -0.39)) + self.f.salt).sin() * 0.10
                + (p.dot(vec3(2.3, -1.73, 1.84))).sin() * 0.073;
            col = c.lerp(
                OXIDE,
                (0.15 + patina + 0.22 * (1. - p.y * 0.8).clamp(0., 1.)).clamp(0., 0.48),
            );
        }
        let i = self
            .m
            .v(self.f.point(p), self.f.dir(n), col, 4.25, 0.86 + 0.14 * n.y);
        self.m
            .motion([k, 0., 0., if k == GLASS { 0.58 } else { 0. }]);
        i
    }

    pub(super) fn plate(&mut self, p: [Vec3; 4], n: Vec3, c: Vec3, k: f32) {
        let [a, b, d, e] = p.map(|x| self.v(x, n, c, k));
        self.m.quad(a, b, d, e);
    }

    // Six planes with chipped bevels between them. Widths can differ at
    // either end, for the wedge-shaped voussoirs of the larger arches.
    pub(super) fn stone(&mut self, p: Vec3, h: Vec3, q: Quat, taper: f32, c: Vec3, k: f32) {
        let r = (h.min_element() * 0.26).min(0.079);
        let tint = if k == MARBLE {
            0.93 + 0.093 * (p.dot(vec3(8.1, 13.5, 9.3)) + self.f.salt).sin()
        } else {
            1.
        };
        let start = self.m.vtx.len() as u32;
        let mut rows = [[0u32; 8]; 3];
        for (axis, a) in [X, Y, Z].into_iter().enumerate() {
            for i in 0..8 {
                let sign = vec3(
                    if i & 1 == 0 { -1. } else { 1. },
                    if i & 2 == 0 { -1. } else { 1. },
                    if i & 4 == 0 { -1. } else { 1. },
                );
                let nick = if k == MARBLE {
                    let cut = (p.dot(vec3(7.5, 3.81, 19.32)) + i as f32 * 8.17 + self.f.salt).sin();
                    0.72 + 0.292 * cut + 1.45 * cut.max(0.).powi(8)
                } else {
                    1.
                };
                let mut pt = sign * (h - r * (Vec3::ONE - a) * nick);
                pt.x *= 1. + taper * pt.y / h.y;
                let n = q * ((a * sign) + sign * 0.14).normalize();
                rows[axis][i] = self.v(
                    p + q * pt,
                    n,
                    c * tint * (0.93 + 0.11 * sign.y - 0.092 * nick),
                    k,
                );
            }
        }
        for axis in 0..3 {
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            let [a, b, d] = [axis, u, v].map(|j| 1 << j);
            let f = rows[axis];
            self.m.quad(f[0], f[d], f[b + d], f[b]);
            self.m.quad(f[a], f[a + b], f[a + b + d], f[a + d]);
            for i in [0, a, b, a + b] {
                self.m.quad(f[i], rows[u][i], rows[u][i + d], f[i + d]);
            }
        }
        for i in 0..8 {
            self.m.tri(start + i, start + 8 + i, start + 16 + i);
        }
    }
    pub(super) fn block(&mut self, p: Vec3, h: Vec3, c: Vec3) {
        self.stone(p, h, Quat::IDENTITY, 0., c, MARBLE);
    }
    pub(super) fn shaft(
        &mut self,
        a: Vec3,
        b: Vec3,
        r: f32,
        s: f32,
        c: Vec3,
        k: f32,
        sides: usize,
    ) {
        let u = (b - a).normalize_or(Y);
        let x = u.any_orthonormal_vector();
        let z = u.cross(x);
        let base = self.m.vtx.len() as u32;
        let fluted = matches!(sides, 42 | 48 | 54) && k == MARBLE;
        for i in 0..sides {
            let t = TAU * i as f32 / sides as f32;
            let d = x * t.cos() + z * t.sin();
            let flute = if fluted && i % 3 == 1 { 0.907 } else { 1. };
            let nv = if fluted {
                d + (x * t.sin() - z * t.cos()) * (i as f32 % 3. - 1.) * 0.45
            } else {
                d
            };
            let n = (nv + u * (r - s) / (b - a).length().max(0.0001)).normalize();
            self.v(a + d * r * flute, n, c * (flute * flute * 0.87), k);
            self.v(b + d * s * flute, n, c * (flute * flute), k);
        }
        let a = self.v(a, -u, c * 0.76, k);
        let b = self.v(b, u, c, k);
        for i in 0..sides as u32 {
            let l = base + 2 * i;
            let h = base + 2 * ((i + 1) % sides as u32);
            self.m.quad(l, h, h + 1, l + 1);
            self.m.tri(a, h, l);
            self.m.tri(b, l + 1, h + 1);
        }
    }
    pub(super) fn hoop(&mut self, o: Vec3, n: Vec3, r: f32, w: f32, c: Vec3, k: f32) {
        let x = n.any_orthonormal_vector();
        let z = n.cross(x);
        let segments = if r > 1. { 64 } else { 28 };
        let first = self.m.vtx.len() as u32;
        for i in 0..segments {
            let t = TAU * i as f32 / segments as f32;
            let d = x * t.cos() + z * t.sin();
            for j in 0..8 {
                let t = TAU * j as f32 / 8.;
                let normal = d * t.cos() + n * t.sin();
                self.v(o + d * r + normal * w, normal, c, k);
            }
        }
        for i in 0..segments {
            for j in 0..8 {
                let v = |u: u32, v: u32| first + ((i + u) % segments) * 8 + (j + v) % 8;
                self.m.quad(v(0, 0), v(1, 0), v(1, 1), v(0, 1));
            }
        }
    }
    pub(super) fn relic(&mut self, o: Vec3, q: Quat, h: Vec3, id: usize) {
        let model = recovery::stone(id);
        let start = self.m.vtx.len() as u32;
        for v in &model.vertices {
            let n = (q * (Vec3::from(v.nrm) / h)).normalize_or(Y);
            let c = if id >= 16 {
                Vec3::from_slice(&v.col).powf(1. / 2.18)
            } else {
                HONEY * 0.85
            };
            self.v(o + q * (Vec3::from(v.pos) * h), n, c, MARBLE);
        }
        self.m.idx.extend(model.indices.iter().map(|i| i + start));
    }

    // A column assembled from separate drums. The missing capital exposes
    // one of the original Cove's rough-hewn fracture surfaces.
    pub(super) fn column(&mut self, p: Vec3, r: f32, h: f32, broken: bool) {
        self.block(p + Y * 0.13, vec3(r * 1.52, 0.34, r * 1.52), HONEY);
        self.shaft(
            p + Y * 0.43,
            p + Y * 0.66,
            r * 1.39,
            r * 1.17,
            IVORY,
            MARBLE,
            24,
        );
        self.shaft(
            p + Y * 0.65,
            p + Y * 0.78,
            r * 1.12,
            r * 1.12,
            GOLD,
            BRASS,
            24,
        );
        let end = h - if broken { 0.83 } else { 0.46 };
        if end > 0.78 {
            let cnt = ((end - 0.78) / 1.15).ceil() as i32;
            for i in 0..cnt {
                let t = i as f32 / cnt as f32;
                let u = (i + 1) as f32 / cnt as f32;
                self.shaft(
                    p + Y * (0.77 + t * (end - 0.78)),
                    p + Y * (0.78 + u * (end - 0.78)),
                    r * (1. - t * 0.14),
                    r * (1. - u * 0.14),
                    IVORY,
                    MARBLE,
                    48,
                );
                if i > 0 {
                    self.shaft(
                        p + Y * (0.76 + t * (end - 0.78)),
                        p + Y * (0.79 + t * (end - 0.78)),
                        r * (1.01 - t * 0.14),
                        r * (1.01 - t * 0.14),
                        HONEY,
                        MARBLE,
                        24,
                    );
                }
            }
        }
        if broken {
            self.relic(
                p + Y * (end.max(0.76) + 0.33),
                Quat::IDENTITY,
                vec3(r * 0.88, 0.39, r * 0.88),
                17,
            );
        } else {
            self.shaft(
                p + Y * end,
                p + Y * (end + 0.26),
                r * 0.94,
                r * 1.35,
                IVORY,
                MARBLE,
                32,
            );
            self.hoop(p + Y * (end + 0.06), Y, r * 1.02, 0.055, GOLD, BRASS);
            self.block(p + Y * (h - 0.105), vec3(r * 1.42, 0.11, r * 1.42), IVORY);
        }
    }
}
