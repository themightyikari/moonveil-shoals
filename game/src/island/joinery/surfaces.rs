use super::*;

impl Yard<'_> {
    // Bands stand proud of the post on both faces, inside the bay edge.
    pub(super) fn bound_post(&mut self, x: f32, height: f32) {
        self.stock(
            vec3(x, 0.005, 0.),
            vec3(x, height - 0.005, 0.),
            X * 0.076,
            Z * 0.122,
            0.036,
            OAK,
        );
        for y in [0.239, height * 0.5, height - 0.239] {
            self.slab(x, y, 0., 0.168, 0.062, 0.261, ASH);
            for s in [-1., 1.] {
                self.rivet(vec3(x, y, s * 0.131), 0.016, PINE);
            }
        }
    }

    // A light wood inlay follows the grain along the two broad faces.
    // Each lozenge has an open centre and four mitred ends.
    pub(super) fn inlay(&mut self, a: Vec3, b: Vec3, depth: f32, count: usize) {
        let along = (b - a).normalize();
        let across = Z.cross(along);
        let step = (b - a) / count as f32;
        for side in [-1., 1.] {
            for i in 0..count {
                let p = a + step * (i as f32 + 0.5) + Z * (side * depth);
                let diamond = |end, width| {
                    [
                        p + step * end,
                        p + across * (width * side),
                        p - step * end,
                        p - across * (width * side),
                    ]
                };
                let outer = diamond(0.495, 0.038);
                let inner = diamond(0.292, 0.020);
                for j in 0..4 {
                    let k = (j + 1) % 4;
                    self.face(
                        [outer[j], outer[k], inner[k], inner[j]],
                        if j % 2 == 0 { PINE } else { TEAK.lit(1.22) },
                        along,
                        i as f32,
                    );
                }
            }
        }
    }

    pub(super) fn wall(&mut self, t: usize, h: f32) {
        self.field(t, -BAY, BAY, 0., if t < 6 { h - 0.083 } else { h });
        if t == 0 {
            for x in [-1.51, 0., 1.51] {
                self.bound_post(x, h);
            }
            for y in [0.055, h - 0.055] {
                self.rail(-BAY, BAY, y, 0., 0.110, 0.212, OAK);
            }
        } else if t < 6 {
            let beam = [OAK, TEAK, OAK, ASH, TEAK, ASH][t];
            for s in [-1., 1.] {
                self.post(s * 1.521, 0., 0., h - 0.102, 0.149, 0.254, beam);
                let z = s * 0.096;
                if t == 2 || t == 5 {
                    for side in [-1., 1.] {
                        self.rod(
                            vec3(0., 0.13, z),
                            vec3(side * 1.47, if t == 2 { h - 0.13 } else { h * 0.54 }, z),
                            0.095,
                            beam,
                        );
                    }
                }
                if t == 1 {
                    for i in 0..4 {
                        let l = -1.45 + i as f32 * 0.725;
                        for y in [0.24, h - 0.24] {
                            self.slab(l + 0.3625, y, z, 0.725, 0.04, 0.04, PINE)
                        }
                        for x in [l + 0.06, l + 0.665] {
                            self.slab(x, h * 0.5, z, 0.04, h - 0.48, 0.04, PINE)
                        }
                    }
                }
                for x in [-1.525, 0., 1.525] {
                    for y in [0.12, h - 0.12] {
                        self.rivet(
                            vec3(x, y, s * 0.128),
                            0.021,
                            if t == 1 { BRASS } else { IRON },
                        );
                    }
                }
            }
            self.post(0., 0., 0., h - 0.102, 0.126, 0.245, beam);
            for y in [0.075, h - 0.075] {
                self.rail(-BAY, BAY, y, 0., 0.15, 0.233, beam)
            }
            if t == 3 {
                for y in [0.21, h - 0.21] {
                    self.rail(-BAY, BAY, y, 0., 0.044, 0.24, BRASS)
                }
            }
        }
    }
    pub(super) fn field(&mut self, t: usize, l: f32, r: f32, b: f32, top: f32) {
        let cx = (l + r) * 0.5;
        let cy = (b + top) * 0.5;
        let w = r - l;
        let h = top - b;
        // Recess the backing at exposed end grain, but let neighbouring
        // panels meet continuously at the sill and lintel.
        let left = l.max(-BAY + 0.006);
        let right = r.min(BAY - 0.006);
        let backing = |yard: &mut Self, depth, tone| {
            yard.slab(
                (left + right) * 0.5,
                cy,
                0.,
                right - left,
                h - 0.006,
                depth,
                tone,
            );
        };
        match t {
            0 | 3 => {
                // Cut each course at the jamb so the joints line up across
                // adjacent walls, doors and windows.
                backing(self, 0.101, ASH.lit(0.56));
                let rows = if t == 0 { 8 } else { 15 };
                let pitch = HIGH / rows as f32;
                for i in 0..rows {
                    let lo = b.max(i as f32 * pitch);
                    let hi = top.min((i + 1) as f32 * pitch);
                    if hi - lo < 0.010 {
                        continue;
                    }
                    let y = (lo + hi) * 0.5;
                    if t == 0 {
                        self.stock(
                            vec3(l, y, 0.),
                            vec3(r, y, 0.),
                            Y * ((hi - lo) * 0.5 - 0.002),
                            Z * 0.093,
                            0.038,
                            PINE.lit(if i % 2 == 0 { 0.89 } else { 1. }),
                        );
                    } else {
                        let depth = 0.145 + 0.008 * self.rand();
                        self.rail(l, r, y, 0., hi - lo - 0.002, depth, ASH);
                    }
                }
            }
            6..=9 => self.courses(l, r, b, top, 0.304, t),
            2 | 5 => backing(self, 0.125, if t == 2 { PLASTER } else { MARBLE }),
            4 => {
                self.slab(cx, cy, 0., w, h, 0.066, REED);
                let n = (h / 0.075).ceil() as usize;
                let pitch = h / n as f32;
                for i in 0..n {
                    let y = b + (i as f32 + 0.5) * pitch;
                    self.slab(
                        cx,
                        y,
                        0.,
                        w - 0.005,
                        pitch - 0.009,
                        0.092,
                        REED.lit(if i % 3 == 0 { 0.84 } else { 1. }),
                    )
                }
                let n = (w / 0.218).ceil() as usize;
                for i in 0..n {
                    let x = l + (i as f32 + 0.5) * w / n as f32;
                    self.slab(x, cy, 0., 0.033, h, 0.112, OAK);
                }
            }
            _ => {
                backing(self, 0.09, TEAK.lit(0.42));
                let n = (w / 0.167).round().max(1.) as usize;
                for i in 0..n {
                    let u = (i as f32 + 0.5) / n as f32;
                    let d = 0.145 + 0.008 * self.rand();
                    self.post(l + u * w, 0., b, top, w / n as f32 - 0.002, d, TEAK);
                }
            }
        }
    }
    pub(super) fn floor(&mut self, t: usize) {
        // Recess all joists and mortar so the walk surface stays at 16 cm.
        self.slab(
            0.,
            0.047,
            0.,
            3.194,
            0.094,
            3.194,
            if t < 5 { ASH } else { MORTAR },
        );
        if t == 9 {
            for i in 0..8 {
                for j in 0..8 {
                    let x = (i as f32 - 3.5) * 0.4;
                    let z = (j as f32 - 3.5) * 0.4;
                    let edge = i == 0 || j == 0 || i == 7 || j == 7;
                    let f = if edge {
                        BASALT
                    } else if (i + j) % 2 == 0 {
                        MARBLE
                    } else {
                        MARBLE.lit(0.88)
                    };
                    self.slab(x, 0.119, z, 0.396, 0.064, 0.396, f);
                    if !edge && (i + j) % 2 == 0 {
                        let a = vec3(x, 0.155, z);
                        for angle in [0., PI * 0.25] {
                            let (s, c) = angle.sin_cos();
                            self.stock(
                                a - Y * 0.004,
                                a + Y * if angle == 0. { 0.002 } else { 0.004 },
                                vec3(c, 0., s) * 0.111,
                                vec3(-s, 0., c) * 0.111,
                                0.,
                                if angle == 0. { BRICK } else { SLATE },
                            );
                        }
                        self.slab(x, 0.160, z, 0.104, 0.006, 0.104, BRASS)
                    } else if edge {
                        self.slab(x, 0.154, z, 0.19, 0.006, 0.19, BRASS);
                        self.slab(x, 0.158, z, 0.145, 0.004, 0.145, BASALT);
                    }
                }
            }
        } else if t == 1 {
            for i in 0..4 {
                for j in 0..4 {
                    let x = (i as f32 - 1.5) * 0.8;
                    let z = (j as f32 - 1.5) * 0.8;
                    for b in 0..5 {
                        let v = (b as f32 - 2.) * 0.16;
                        let f = if b == 2 { TEAK.lit(1.19) } else { TEAK };
                        if (i + j) % 2 == 0 {
                            self.slab(x + v, 0.125, z, 0.156, 0.07, 0.793, f)
                        } else {
                            self.slab(x, 0.125, z + v, 0.793, 0.07, 0.156, f)
                        }
                    }
                }
            }
        } else if t <= 4 {
            let n = [16, 20, 12, 18, 32][t];
            let pitch = 3.2 / n as f32;
            for i in 0..n {
                let x = -BAY + (i as f32 + 0.5) * pitch;
                let f = [PINE, TEAK, OAK, ASH, REED][t];
                self.stock(
                    vec3(x, 0.125, -BAY),
                    vec3(x, 0.125, BAY),
                    X * (pitch * 0.5 - 0.001),
                    Y * 0.035,
                    0.005,
                    f,
                );
                if t == 2 || t == 3 {
                    for z in [-1.44, 1.44] {
                        self.slab(
                            x,
                            0.159,
                            z,
                            0.028,
                            0.008,
                            0.028,
                            if t == 3 { BRASS } else { IRON },
                        )
                    }
                }
            }
            if t == 4 {
                for z in [-1.49, -0.72, 0., 0.72, 1.49] {
                    self.rail(-BAY, BAY, 0.151, z, 0.024, 0.054, OAK)
                }
            }
        } else {
            let (cols, n, f) = match t {
                5 => (5, 10, BRICK),
                6 => (4, 5, STONE),
                7 => (4, 4, MARBLE),
                _ => (3, 4, BASALT),
            };
            let width = 3.2 / cols as f32;
            let depth = 3.2 / n as f32;
            for j in 0..n {
                let shift = if t != 7 && j % 2 == 0 { 0.5 } else { 0. };
                let z = -BAY + (j as f32 + 0.5) * depth;
                for i in 0..=cols {
                    let x = -BAY + (i as f32 - shift) * width;
                    let l = x.max(-BAY);
                    let r = (x + width).min(BAY);
                    if r - l < 0.04 {
                        continue;
                    }
                    let tile = if t == 7 && (i + j) % 2 == 1 {
                        MARBLE.lit(0.79)
                    } else {
                        f
                    };
                    self.slab(
                        (r + l) * 0.5,
                        0.126,
                        z,
                        r - l - 0.008,
                        0.068,
                        depth - 0.008,
                        tile,
                    );
                }
            }
        }
    }
    pub(super) fn grating(&mut self, t: usize) {
        let f = if t == 0 { STEEL } else { IRON };
        for s in [-1., 1.] {
            self.slab(0., 0.08, s * 1.53, 3.2, 0.16, 0.14, f);
            self.slab(s * 1.53, 0.08, 0., 0.14, 0.16, 2.92, f);
            for i in -4..=4 {
                let q = i as f32 * 0.343;
                self.slab(q, 0.158, s * 1.53, 0.035, 0.006, 0.035, BRASS);
            }
        }
        for i in -8..=8 {
            let q = i as f32 * 0.169;
            self.slab(q, 0.113, 0., 0.042, 0.092, 2.92, f);
            if t == 0 || i % 3 == 0 {
                self.slab(0., 0.067, q, 2.92, 0.064, 0.042, f.lit(0.87));
            }
        }
    }
    pub(super) fn fence(&mut self, t: usize, h: f32) {
        if t == 5 {
            for i in 0..4 {
                for j in 0..3 {
                    let x = (i as f32 - 1.5) * 0.8;
                    let y = (j as f32 + 0.5) * h / 3.;
                    self.slab(x, y, 0., 0.797, h / 3. - 0.005, 0.123, STEEL);
                    for s in [-1., 1.] {
                        for a in [-1., 1.] {
                            for b in [-1., 1.] {
                                self.rivet(
                                    vec3(x + a * 0.33, y + b * 0.34, s * 0.065),
                                    0.024,
                                    BRASS,
                                )
                            }
                        }
                    }
                }
            }
            self.rail(-BAY, BAY, 0.072, 0., 0.144, 0.19, IRON);
            self.rail(-BAY, BAY, h - 0.072, 0., 0.144, 0.19, IRON);
            return;
        }
        let f = if t == 9 { COPPER } else { IRON };
        for x in [-1.535, 0., 1.535] {
            self.post(x, 0., 0., h, 0.127, 0.124, f)
        }
        let rail = if t == 3 { h - 0.24 } else { h - 0.08 };
        for y in [0.082, rail] {
            self.rail(-BAY, BAY, y, 0., 0.135, 0.143, f)
        }
        for i in -8..=8 {
            if i == 0 {
                continue;
            }
            let x = i as f32 * 0.17;
            self.slab(x, h * 0.5, 0., 0.035, h - 0.13, 0.043, f);
            if t == 3 {
                self.stock(
                    vec3(x - 0.045, h - 0.103, 0.),
                    vec3(x + 0.045, h - 0.103, 0.),
                    Y * 0.095,
                    Z * 0.027,
                    0.024,
                    BRASS,
                )
            }
            if t == 4 || t == 9 {
                self.slab(x, h * 0.5, 0., 0.072, 0.155, 0.072, BRASS)
            }
        }
        if t == 4 {
            for i in -4..4 {
                let x = (i as f32 + 0.5) * 0.34;
                for y in [0.321, h - 0.321] {
                    self.circlet(vec3(x, y, 0.042), 0.162, 0.030, 10, COPPER)
                }
            }
        }
        if t == 9 {
            self.rail(-BAY, BAY, h - 0.028, 0., 0.055, 0.205, BRASS)
        }
    }
}
