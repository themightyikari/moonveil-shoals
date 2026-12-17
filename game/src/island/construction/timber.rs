//! Timber construction in metres. Feed the existing oak and rope shaders
//! stock coordinates along each beam, including diagonal struts and stairs.
use super::*;
mod braces;
mod joinery;
mod pier;
const PLANK: Vec3 = Vec3::new(0.46, 0.244, 0.109);
const FRAME: Vec3 = Vec3::new(0.28, 0.123, 0.05);
const END: Vec3 = Vec3::new(0.59, 0.344, 0.154);
const METAL: Vec3 = Vec3::new(0.103, 0.084, 0.067);
const REED: Vec3 = Vec3::new(0.68, 0.421, 0.132);
const ROPE: Vec3 = Vec3::new(0.53, 0.345, 0.165);
struct Yard<'a> {
    m: &'a mut Mesh,
    b: Piece,
    state: u64,
}
// Fresh stock shares plank coordinates with the wreck, without its encrustation.
const OAK: f32 = 34.;
const CORD: f32 = 35.;
const IRON: f32 = 20.;
const GUIDE: f32 = 1.;

impl Yard<'_> {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.b.p + self.b.offset + self.b.right() * x + Vec3::Y * y + self.b.side() * z
    }
    fn rand(&mut self) -> f32 {
        self.state = world::mix(self.state.wrapping_add(2029));
        ((self.state >> 40) as u32) as f32 / 16777216.
    }
    // Planed timber with a small chamfer on the long edges. The cut face
    // has its own normal and rests in the cross-section plane.
    fn member(
        &mut self,
        a: Vec3,
        z: Vec3,
        w: f32,
        h: f32,
        hint: Vec3,
        c: Vec3,
        style: f32,
        cut: f32,
    ) {
        let axis = (z - a).normalize_or_zero();
        if axis == Vec3::ZERO {
            return;
        }
        let cross = axis.cross(hint).normalize_or_zero();
        if cross == Vec3::ZERO {
            return;
        }
        let up = cross.cross(axis);
        let x = w * 0.5;
        let y = h * 0.5;
        let k = cut.min(x * 0.82).min(y * 0.82);
        let guide = style == GUIDE;
        let ring = if k > 0. {
            [
                (x, y - k),
                (x - k, y),
                (-x + k, y),
                (-x, y - k),
                (-x, -y + k),
                (-x + k, -y),
                (x - k, -y),
                (x, -y + k),
            ]
        } else {
            [
                (x, y),
                (-x, y),
                (-x, -y),
                (x, -y),
                (0., 0.),
                (0., 0.),
                (0., 0.),
                (0., 0.),
            ]
        };
        let count = if k > 0. { 8 } else { 4 };
        let seed = self.rand() * 10.;
        let tint = if guide {
            c
        } else {
            c * (0.88 + 0.24 * self.rand())
        };
        let len = a.distance(z);
        let coord = |i: usize| cross * ring[i].0 + up * ring[i].1;
        let mat = if guide { GUIDE } else { style };
        for i in 0..count {
            let p = coord(i);
            let q = coord((i + 1) % count);
            let normal = axis.cross(q - p).normalize();
            let edge = (q - p).normalize();
            let uv_shift = seed * 0.16;
            let first = self.m.vtx.len() as u32;
            for (v, s, t) in [
                (a + p, 0., p),
                (z + p, len, p),
                (z + q, len, q),
                (a + q, 0., q),
            ] {
                self.m.v(v, normal, tint, 4.25, 0.95);
                self.m
                    .motion([mat, 64. + s + seed, t.dot(edge) + uv_shift, t.dot(normal)])
            }
            self.m.quad(first, first + 1, first + 2, first + 3)
        }
        for (end, n) in [(a, -axis), (z, axis)] {
            let first = self.m.vtx.len() as u32;
            for j in 0..count {
                let i = if end == z { count - 1 - j } else { j };
                let pos = coord(i);
                let tone = if mat == OAK {
                    tint.lerp(END, 0.28)
                } else {
                    tint
                };
                self.m.v(end + pos, n, tone, 4.25, 0.91);
                self.m
                    .motion([mat, 64. + pos.dot(up) + seed, pos.dot(cross), seed]);
            }
            for j in 2..count as u32 {
                self.m.tri(first, first + j - 1, first + j)
            }
        }
    }
    fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, c: Vec3) {
        let hint = if (b - a).normalize_or_zero().y.abs() > 0.96 {
            self.b.side()
        } else {
            Vec3::Y
        };
        self.member(a, b, w, h, hint, c, OAK, 0.012)
    }
    fn peg(&mut self, p: Vec3, n: Vec3, r: f32) {
        let hint = if n.y.abs() > 0.96 {
            self.b.side()
        } else {
            Vec3::Y
        };
        self.member(
            p - n * 0.01,
            p + n * 0.004,
            r,
            r,
            hint,
            METAL,
            IRON,
            r * 0.27,
        )
    }
    fn run(&mut self, x0: f32, x1: f32, y: f32, z: f32, w: f32, h: f32, c: Vec3) {
        self.beam(self.at(x0, y, z), self.at(x1, y, z), w, h, c)
    }
    fn upright(&mut self, x: f32, z: f32, y0: f32, y1: f32, w: f32, c: Vec3) {
        self.beam(self.at(x, y0, z), self.at(x, y1, z), w, w, c)
    }
    fn deck(&mut self, site: &[Piece]) {
        let top = self.b.p;
        let pier = self.b.kind == PIER;
        let rich = if pier {
            PLANK.lerp(Vec3::new(0.48, 0.34, 0.22), 0.47)
        } else {
            PLANK
        };
        let side = self.b.side();
        let right = self.b.right();
        let masonry=!pier && super::super::furnish::heavy_bay(top);
        for (i, &off) in POSTS.iter().enumerate() {
            let p = top + off;
            let low = p - Vec3::Y * (self.b.legs[i] + 0.14);
            if masonry && self.b.legs[i]>0.29{
                super::super::joinery::pier_base(self.m,p-Vec3::Y*0.10,(self.b.legs[i]+0.06).min(3.2));
                continue
            }
            self.beam(low, p - Vec3::Y * 0.11, 0.195, 0.195, FRAME);
            if self.b.legs[i] > 0.73 {
                // Knee braces transfer the deck load to its corner piles.
                let inward = -right * off.dot(right).signum();
                self.beam(
                    p - Vec3::Y * 0.72,
                    p + inward * 0.51 - Vec3::Y * 0.16,
                    0.094,
                    0.123,
                    FRAME,
                );
                self.member(
                    p - Vec3::Y * 0.48,
                    p - Vec3::Y * 0.42,
                    0.207,
                    0.207,
                    side,
                    METAL,
                    IRON,
                    0.015,
                );
            }
        }
        for x in [-CORNER, 0., CORNER] {
            self.beam(
                self.at(x, -0.165, -HALF),
                self.at(x, -0.165, HALF),
                0.155,
                0.152,
                FRAME,
            )
        }
        for end in [-1., 1.] {
            self.run(-1.535, 1.535, -0.192, 1.47 * end, 0.11, 0.19, FRAME);
        }
        for i in 0..16 {
            let z = -1.50 + i as f32 * 0.20;
            let inset = 0.003 + 0.009 * self.rand();
            let tone = rich * (0.89 + self.rand() * 0.21);
            self.run(-HALF + inset, HALF - inset, -0.049, z, 0.196, 0.098, tone);
            for x in [-CORNER, CORNER] {
                self.peg(self.at(x, 0., z), Vec3::Y, 0.028)
            }
        }
        if pier {
            // Edge binding, short cleats and an access ladder at the seaward end.
            // The fittings disappear where another tile abuts this one.
            let face = -side;
            if exposed(site, self.b, face)
                && !site
                    .iter()
                    .any(|v| v.kind == DOOR && v.side() == face && v.shares(top))
            {
                for x in [-1.27, 1.27] {
                    self.upright(x, -1.415, 0., 0.23, 0.14, FRAME);
                    self.run(x - 0.21, x + 0.21, 0.229, -1.415, 0.135, 0.08, PLANK);
                    for k in 0..3 {
                        let start = self.at(x, 0.079 + k as f32 * 0.025, -1.415);
                        self.member(
                            start,
                            start + Vec3::Y * 0.024,
                            0.165,
                            0.165,
                            side,
                            ROPE,
                            CORD,
                            0.032,
                        );
                    }
                }
                for x in [-0.393, 0.393] {
                    self.upright(x, -1.644, -1.12, 0.10, 0.078, FRAME)
                }
                for rung in 1..=4 {
                    self.run(
                        -0.445,
                        0.445,
                        -0.255 * rung as f32,
                        -1.69,
                        0.09,
                        0.068,
                        PLANK,
                    )
                }
            }
        } else {
            for dir in SIDES {
                let count = stair_count(self.b, dir);
                if count == 0 || !exposed(site, self.b, dir) {
                    continue;
                }
                let across = Vec3::Y.cross(dir);
                for k in 0..count {
                    let p = top + dir * (HALF + 0.135 + 0.27 * k as f32)
                        - Vec3::Y * (0.219 + 0.18 * k as f32);
                    self.beam(p - across * 0.73, p + across * 0.73, 0.267, 0.078, rich);
                }
                for sign in [-1., 1.] {
                    let a = top + dir * HALF + across * sign * 0.56 - Vec3::Y * 0.177;
                    self.beam(
                        a,
                        a + (dir * 0.27 - Vec3::Y * 0.18) * count as f32,
                        0.095,
                        0.16,
                        FRAME,
                    )
                }
            }
        }
    }
    fn wall(&mut self) {
        let door = self.b.kind == DOOR;
        let z = HALF - 0.08;
        for x in [-1.485, 1.485] {
            self.upright(x, z, 0., HIGH, 0.154, FRAME)
        }
        self.run(-1.59, 1.59, HIGH - 0.09, z, 0.165, 0.176, FRAME);
        // Planks share a header above either a doorway or an open light.
        let open = if door { 0.721 } else { 0.54 };
        let header = if door { 2.13 } else { 1.98 };
        for k in 0..13 {
            let y = (k as f32 + 0.5) * 0.18;
            if (door || y > 1.02) && y < header {
                self.run(-1.467, -open, y, z, 0.08, 0.177, PLANK);
                self.run(open, 1.467, y, z, 0.08, 0.177, PLANK)
            } else {
                self.run(-1.467, 1.467, y, z, 0.08, 0.177, PLANK);
            }
        }
        for sign in [-1., 1.] {
            let base = if door { 0. } else { 1.03 };
            self.upright((open + 0.033) * sign, z, base, header + 0.11, 0.122, FRAME);
            let outside = z + 0.055;
            self.beam(
                self.at(sign * 1.416, 0.21, outside),
                self.at(sign * (open + 0.108), 1.99, outside),
                0.055,
                0.094,
                FRAME,
            );
            for y in [0.19, 2.08] {
                self.peg(self.at(sign * 1.485, y, z + 0.075), self.b.side(), 0.042)
            }
        }
        self.run(
            -open - 0.17,
            open + 0.17,
            header + 0.061,
            z,
            0.155,
            0.121,
            FRAME,
        );
        if !door {
            self.run(-0.75, 0.75, 1.053, z, 0.235, 0.102, END);
            self.upright(0., z, 1.08, 1.99, 0.052, FRAME);
        }
    }
    fn roof(&mut self) {
        // Posts are part of the canopy so an open shelter is also a valid build.
        for z in [-1.34, 1.34] {
            self.run(-1.695, 1.695, HIGH - 0.05, z, 0.12, 0.116, FRAME);
            for sign in [-1., 1.] {
                self.upright(sign * 1.34, z, 0., HIGH, 0.143, FRAME);
                self.beam(
                    self.at(sign * 1.34, 2.04, z),
                    self.at(sign * 0.92, HIGH, z),
                    0.089,
                    0.095,
                    FRAME,
                );
            }
        }
        for z in [-1.53, -0.48, 0.48, 1.53] {
            for s in [-1., 1.] {
                self.beam(
                    self.at(0., HIGH + 0.80, z),
                    self.at(s * 1.723, HIGH - 0.083, z),
                    0.082,
                    0.114,
                    FRAME,
                )
            }
        }
        for s in [-1., 1.] {
            // Break each pitched plane into overlapping rush bundles. Successive
            // courses cover the ties and leave irregular cut ends along the eaves.
            for row in 0..4 {
                let inner = row as f32 * 0.405;
                let y = HIGH + 0.95 - inner * 0.52 - row as f32 * 0.031;
                for strip in 0..23 {
                    let z = (strip as f32 - 11.) * 0.141;
                    let run = 0.534 + 0.045 * self.rand();
                    let shade = REED * (0.77 + self.rand() * 0.33);
                    let start = self.at(s * inner, y, z);
                    let end = self.at(s * (inner + run), y - run * 0.52 - 0.023, z);
                    self.member(start, end, 0.146, 0.121, Vec3::Y, shade, CORD, 0.015);
                }
            }
        }
        self.beam(
            self.at(0., HIGH + 1., -1.67),
            self.at(0., HIGH + 1., 1.67),
            0.20,
            0.155,
            END,
        );
        for i in -3..=3 {
            let p = self.at(0., HIGH + 1., i as f32 * 0.50);
            self.member(
                p - self.b.side() * 0.035,
                p + self.b.side() * 0.035,
                0.215,
                0.175,
                Vec3::Y,
                ROPE,
                CORD,
                0.033,
            )
        }
    }
}
impl Yard<'_> {
    fn shore_wall(&mut self) {
        let kind = self.b.kind;
        let z = HALF - 0.08;
        let (_, _, h) = self.b.edge_limits();
        let h = h.min(HIGH);
        if kind == 28 {
            self.upright(0., z, 0., h, 0.19, FRAME);
            for y in [0.1, 2.38] {
                self.run(-0.14, 0.14, y, z, 0.245, 0.12, END)
            }
            return;
        }
        if kind == 29 {
            self.run(-HALF, HALF, 2.41, z, 0.18, 0.18, FRAME);
            return;
        }
        for s in [-1., 1.] {
            self.upright(s * 1.485, z, 0., h, 0.154, FRAME);
            for y in [0.14, h - 0.095] {
                self.peg(self.at(1.485 * s, y, z + 0.079), self.b.side(), 0.039)
            }
        }
        if kind != 9 {
            self.run(-HALF, HALF, h - 0.07, z, 0.18, 0.14, END)
        }
        match kind {
            6 | 7 | 12 | 27 => {
                let rows = if kind == 7 { 6 } else { 13 };
                let step = (h - 0.14) / (rows as f32);
                for i in 0..rows {
                    let y = (i as f32 + 0.5) * step;
                    if kind == 27 && (5..11).contains(&i) {
                        for s in [-1., 1.] {
                            self.run(s * 0.81, s * 1.44, y, z, 0.09, step - 0.004, PLANK)
                        }
                        self.member(
                            self.at(-0.85, y, z),
                            self.at(0.85, y, z),
                            0.18,
                            0.05,
                            self.b.side() + Vec3::Y * 0.5,
                            END,
                            OAK,
                            0.01,
                        );
                    } else {
                        self.run(-1.45, 1.45, y, z, 0.09, step - 0.004, PLANK)
                    }
                }
                for s in [-1., 1.] {
                    self.upright(0.84 * s, z + 0.061, 0., h - 0.12, 0.081, FRAME);
                    if kind == 12 {
                        self.beam(
                            self.at(0., 3.31, z),
                            self.at(s * HALF, 2.49, z),
                            0.12,
                            0.09,
                            FRAME,
                        )
                    }
                }
                if kind == 12 {
                    for j in 0..5 {
                        let x = 1.37 - j as f32 * 0.29;
                        self.run(-x, x, 2.57 + j as f32 * 0.148, z, 0.10, 0.145, PLANK)
                    }
                }
            }
            8 => {
                for i in -5..=5 {
                    self.upright(i as f32 * 0.25, z, 0., 0.91, 0.06, PLANK)
                }
                self.run(-1.52, 1.52, 0.12, z, 0.10, 0.08, FRAME)
            }
            9 => {
                for i in -7..=7 {
                    let x = i as f32 * 0.185;
                    let h = 1.76 + 0.22 * self.rand();
                    self.upright(x, z, -0.02, h, 0.168, PLANK);
                    self.upright(x, z, h, h + 0.07, 0.105, END)
                }
                for y in [0.42, 1.37] {
                    self.run(-HALF, HALF, y, z - 0.11, 0.089, 0.128, FRAME)
                }
            }
            10 | 13 | 26 | 30 => {
                for s in [-1., 1.] {
                    let x = if kind == 13 { 1.41 } else { 1.18 };
                    self.upright(x * s, z, 0., 2.45, 0.156, PLANK);
                    self.beam(
                        self.at(x * s, 2.04, z),
                        self.at((x - 0.44) * s, 2.43, z),
                        0.12,
                        0.11,
                        FRAME,
                    );
                    if kind == 13 {
                        continue;
                    }
                    self.upright(1.34 * s, z, 0., 2.4, 0.17, END);
                    if kind == 26 || kind == 30 {
                        let pos = |u: f32, y: f32| {
                            if kind == 26 {
                                vec3((1.09 - u) * s, y, z)
                            } else {
                                vec3(1.09 * s, y, z - u)
                            }
                        };
                        for i in 0..6 {
                            let u = 0.09 + i as f32 * 0.18;
                            let p = pos(u, 0.06);
                            self.member(
                                self.at(p.x, p.y, p.z),
                                self.at(p.x, 1.84 + 0.12 * u, p.z),
                                0.17,
                                0.07,
                                if kind == 26 {
                                    self.b.side()
                                } else {
                                    self.b.right()
                                },
                                PLANK,
                                OAK,
                                0.009,
                            )
                        }
                        for (y, t) in [(0.36, 0.36), (1.57, 1.57), (0.36, 1.57)] {
                            let u = pos(0., y);
                            let v = pos(1.08, t);
                            self.beam(
                                self.at(u.x, u.y, u.z),
                                self.at(v.x, v.y, v.z),
                                0.132,
                                0.089,
                                FRAME,
                            )
                        }
                        for y in [0.36, 1.57] {
                            self.peg(self.at(s * 1.12, y, z + 0.08), self.b.side(), 0.058)
                        }
                    }
                }
            }
            11 => {
                for i in -6..=6 {
                    self.upright(i as f32 * 0.21, z, 0., 2.40, 0.049, PLANK)
                }
                for j in 0..10 {
                    self.run(
                        -1.48,
                        1.48,
                        0.14 + j as f32 * 0.24,
                        z + 0.034,
                        0.043,
                        0.054,
                        END,
                    )
                }
            }
            14 => {
                for s in [-1., 1.] {
                    let d = z + s * 0.05;
                    self.beam(
                        self.at(-1.48 * s, 0.06, d),
                        self.at(1.48 * s, 2.36, d),
                        0.092,
                        0.13,
                        PLANK,
                    )
                }
                self.run(-1.5, 1.5, 0.06, z, 0.14, 0.12, FRAME)
            }
            _ => {}
        }
    }
    fn steps(&mut self) {
        let ramp = self.b.kind == 25;
        let count=self.b.entry_steps();
        let rise=count as f32*0.17;
        let run=count as f32*0.24;
        for s in [-0.68, 0.68] {
            self.beam(
                self.at(s, -0.10, HALF - 0.05),
                self.at(s, -rise-0.15, HALF + run+0.05),
                0.125,
                0.155,
                FRAME,
            );
        }
        if ramp {
            for i in -4..=4 {
                let x = i as f32 * 0.18;
                self.beam(
                    self.at(x, -0.05, HALF),
                    self.at(x, -1.41, HALF + 1.92),
                    0.174,
                    0.088,
                    PLANK,
                );
            }
        } else {
            for s in [-0.68,0.68] {
                let p=self.at(s,-rise-0.09,HALF+run-0.13);
                let floor=terrain::floor(p.x,p.z);
                if p.y-floor>0.04 {
                    self.beam(p.with_y((floor-0.10).max(p.y-3.2)),p,0.146,0.146,FRAME)
                }
            }
            for i in 0..count {
                self.run(
                    -0.84,
                    0.84,
                    -0.215 - i as f32 * 0.17,
                    HALF + 0.12 + 0.24 * i as f32,
                    0.269,
                    0.084,
                    PLANK,
                )
            }
        }
    }
    fn fitout(&mut self, e: Vec3) {
        let k = self.b.kind;
        let top = match k {
            22 => 0.86,
            20 => 0.40,
            _ => e.y,
        };
        let w = e.x;
        let d = e.z;
        for x in [-w + 0.09, w - 0.09] {
            for z in [-d + 0.085, d - 0.085] {
                self.upright(x, z, 0., top - 0.04, 0.098, FRAME);
                self.peg(self.at(x, top, z), Vec3::Y, 0.024);
            }
        }
        let count = (d * 12.).ceil() as usize;
        let step = 2. * d / count as f32;
        for i in 0..count {
            self.run(
                -w,
                w,
                top - 0.044,
                -d + (i as f32 + 0.5) * step,
                step - 0.004,
                0.086,
                END,
            )
        }
        for s in [-1., 1.] {
            self.run(
                -w + 0.06,
                w - 0.06,
                top - 0.135,
                (d - 0.08) * s,
                0.082,
                0.127,
                FRAME,
            );
            if k == 22 {
                self.upright((w - 0.084) * s, d - 0.075, top, 1.34, 0.11, FRAME)
            }
            if k == 21 {
                for i in 0..4 {
                    let y = 0.138 + i as f32 * 0.12;
                    self.run(-w, w, y, (d - 0.054) * s, 0.085, 0.119, PLANK);
                    self.beam(
                        self.at((w - 0.036) * s, y, -d),
                        self.at((w - 0.036) * s, y, d),
                        0.068,
                        0.118,
                        PLANK,
                    )
                }
                for face in [-d, d] {
                    self.member(
                        self.at(w * s * 0.61, 0.03, face),
                        self.at(w * s * 0.61, top, face),
                        0.072,
                        0.032,
                        self.b.side(),
                        METAL,
                        IRON,
                        0.006,
                    )
                }
            }
        }
        if k == 21 {
            self.run(-0.09, 0.09, top - 0.12, -d - 0.025, 0.058, 0.14, METAL)
        }
        if k == 22 {
            self.run(-w, w, 1.32, d - 0.084, 0.19, 0.086, PLANK);
            for i in 0..4 {
                self.run(
                    -0.86,
                    0.18,
                    0.91 + i as f32 * 0.084,
                    d - 0.22,
                    0.094,
                    0.08,
                    PLANK,
                )
            }
        }
        if k == 20 {
            for i in 0..11 {
                let z = -0.45 + i as f32 * 0.09;
                self.member(
                    self.at(-0.99, 0.48, z),
                    self.at(0.97, 0.48, z),
                    0.098,
                    0.16,
                    Vec3::Y,
                    REED,
                    CORD,
                    0.047,
                )
            }
            self.member(
                self.at(-0.77, 0.59, -0.42),
                self.at(-0.77, 0.59, 0.42),
                0.35,
                0.17,
                Vec3::Y,
                ROPE,
                CORD,
                0.068,
            )
        }
    }
    fn canopy(&mut self) {
        let high = self.b.kind == 15;
        let lean = self.b.kind == 16;
        let rise = |x: f32| {
            if high {
                (HALF - x.abs()) * 0.95
            } else if lean {
                (x + HALF) * 0.29
            } else {
                0.
            }
        };
        for x in [-1.34, 1.34] {
            let cap = HIGH + rise(x);
            for z in [-1.34, 1.34] {
                self.upright(x, z, 0., cap, 0.15, FRAME)
            }
            self.beam(
                self.at(x, cap - 0.065, -1.71),
                self.at(x, cap - 0.065, 1.71),
                0.16,
                0.15,
                FRAME,
            )
        }
        for i in -5..=5 {
            let z = i as f32 * 0.331;
            for end in [-1.69, 1.69] {
                self.beam(
                    self.at(0., HIGH + rise(0.), z),
                    self.at(end, HIGH + rise(end), z),
                    0.083,
                    0.136,
                    PLANK,
                )
            }
        }
        if high || lean {
            for i in -9..=9 {
                let z = i as f32 * 0.18;
                for end in [-1.72, 1.72] {
                    let paint = if high { REED } else { END };
                    self.member(
                        self.at(0., HIGH + 0.15 + rise(0.), z),
                        self.at(end, HIGH + rise(end) + 0.15, z),
                        0.183,
                        0.134,
                        Vec3::Y,
                        paint,
                        if high { CORD } else { OAK },
                        0.016,
                    );
                }
            }
            if high {
                let y = HIGH + rise(0.) + 0.23;
                self.beam(
                    self.at(0., y, -1.76),
                    self.at(0., y, 1.76),
                    0.194,
                    0.144,
                    FRAME,
                )
            }
        }
    }
}
pub(super) fn piece(m: &mut Mesh, b: Piece, site: &[Piece]) {
    let state = world::key(
        0x651bc8,
        b.kind as u64,
        (b.p.x * 16.).round() as i32,
        (b.p.z * 16.).round() as i32,
        b.r as u64,
    );
    let mut y = Yard { m, b, state };
    match b.kind {
        31..=40 | 82..=88 => y.bankwork(),
        41 | 42 => {
            for i in 0..if b.kind == 41 { 1 } else { 5 } {
                y.run(
                    -HALF,
                    HALF,
                    if b.kind == 41 {
                        0.045
                    } else {
                        -0.065 - i as f32 * 0.12
                    },
                    HALF - 0.04,
                    0.089,
                    if b.kind == 41 { 0.086 } else { 0.116 },
                    if i % 2 == 0 { END } else { PLANK },
                )
            }
        }
        43..=54 | 89..=93 => y.braces(),
        55..=81 | 94..=101 => y.joinery(),
        PIER | FLOOR => y.deck(site),
        WALL | DOOR => y.wall(),
        ROOF => y.roof(),
        24 | 25 => y.steps(),
        15..=17 => y.canopy(),
        _ if b.wall() => y.shore_wall(),
        _ if b.fit().is_some() => y.fitout(b.fit().unwrap()),
        _ => {}
    }
}
pub(super) fn outline(m: &mut Mesh, b: Piece, color: Vec3) {
    let mut yard = Yard { m, b, state: 0 };
    let u = b.right();
    let n = b.side();
    let pos = |x: f32, y: f32, z: f32| b.p + b.offset + u * x + Vec3::Y * y + n * z;
    let mut line = |a: Vec3, z: Vec3| {
        let hint = if (z - a).normalize_or_zero().y.abs() > 0.96 {
            n
        } else {
            Vec3::Y
        };
        yard.member(a, z, 0.044, 0.044, hint, color, GUIDE, 0.)
    };
    if b.tile() {
        for s in [-1., 1.] {
            line(pos(-HALF, 0.045, s * HALF), pos(HALF, 0.045, s * HALF));
            line(pos(s * HALF, 0.045, -HALF), pos(s * HALF, 0.045, HALF));
        }
        for (i, off) in POSTS.iter().enumerate() {
            let q = b.p + *off;
            line(q + Vec3::Y * 0.063, q - Vec3::Y * b.legs[i]);
        }
        for z in [-0.75, 0., 0.75] {
            line(pos(-HALF, 0.04, z), pos(HALF, 0.04, z))
        }
        for x in [-0.25, 0.25] {
            line(pos(x, 0.05, -1.), pos(0., 0.05, -1.35))
        }
    } else if let Some(e) = b.fit() {
        for s in [-1., 1.] {
            for r in [-1., 1.] {
                line(pos(e.x * s, 0., e.z * r), pos(e.x * s, e.y, e.z * r))
            }
            line(pos(e.x * s, e.y, -e.z), pos(e.x * s, e.y, e.z));
            line(pos(-e.x, e.y, e.z * s), pos(e.x, e.y, e.z * s))
        }
        line(pos(-0.3, e.y, 0.), pos(0., e.y, -e.z));
        line(pos(0.3, e.y, 0.), pos(0., e.y, -e.z));
    } else if b.stair() {
        for s in [-0.8, 0.8] {
            line(pos(s, 0., HALF), pos(s, -1.36, HALF + 1.92))
        }
        for i in 0..=8 {
            let z = HALF + 0.24 * i as f32;
            let h = -0.17 * i as f32;
            line(pos(-0.8, h, z), pos(0.8, h, z))
        }
    } else if b.wall() {
        let (w, lo, h) = b.edge_limits();
        let h = h.min(HIGH);
        for x in [-w, w] {
            line(pos(x, lo, HALF), pos(x, h, HALF));
            if b.kind == 12 {
                line(pos(x, h, HALF), pos(0., h + 0.80, HALF))
            }
        }
        line(pos(-w, h, HALF), pos(w, h, HALF));
        let gap = b.opening();
        if gap > 0. {
            for x in [-gap, gap] {
                line(pos(x, 0., HALF), pos(x, 2.13, HALF))
            }
            line(pos(-gap, 2.13, HALF), pos(gap, 2.13, HALF));
        } else {
            line(pos(-w, lo, HALF), pos(w, lo, HALF));
            line(pos(-w, lo, HALF), pos(w, h, HALF));
        }
    } else {
        let y = |x: f32| {
            HIGH + match b.kind {
                15 => (1.76 - x.abs()) * 0.95,
                16 => (x + HALF) * 0.29,
                17 => 0.,
                _ => (1.76 - x.abs()) * 0.56,
            }
        };
        for z in [-HALF, HALF] {
            for s in [-1., 1.] {
                line(pos(s * 1.34, 0.05, z), pos(s * 1.34, y(s * 1.34), z));
                line(pos(0., y(0.), z), pos(s * 1.76, y(s * 1.76), z))
            }
        }
        for x in [-1.76, 1.76, 0.] {
            line(pos(x, y(x), -HALF), pos(x, y(x), HALF))
        }
    }
}

pub(super) fn pin(m: &mut Mesh, mut p: Vec3, primary: bool) {
    let color = if primary {
        vec3(3.1, 1.76, 0.22)
    } else {
        vec3(0.26, 0.68, 1.24)
    };
    let size = if primary { 0.126 } else { 0.077 };
    p.y += 0.205;
    for y in [-1., 1.] {
        for j in 0..4 {
            let a = p + SIDES[j] * size;
            let b = p + SIDES[(j + 1) % 4] * size;
            let t = p + Vec3::Y * y * size * 1.4;
            let n = (a - p + b - p + t - p).normalize();
            let id = m.vtx.len() as u32;
            for v in [a, b, t] {
                m.v(v, n, color, 2., 0.);
            }
            m.idx.extend([id, id + 1, id + 2, id, id + 2, id + 1])
        }
    }
}
