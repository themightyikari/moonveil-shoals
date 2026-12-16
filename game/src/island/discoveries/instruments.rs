//! Two pieces of maritime machinery made to the same scale and with the
//! same pitted alloys, vitreous lens and lamp materials as Cove's clock.
use super::*;
use crate::util::Rng;
const Y: Vec3 = Vec3::Y;
#[derive(Clone, Copy)]
struct Metal(u32, f32, f32); // sRGB, Cove finish, lamp intensity
const BRONZE: Metal = Metal(0xc18450, 20., 0.);
const GOLD: Metal = Metal(0xf0c783, 20., 0.);
const DARK: Metal = Metal(0x433644, 18., 0.);
const VERDIGRIS: Metal = Metal(0x438086, 20., 0.);
const COPPER: Metal = Metal(0x974f36, 18., 0.);
const GLASS: Metal = Metal(0x185478, 19., 0.08);
const TEAL: Metal = Metal(0x67eafe, 24., 0.64);
const AMBER: Metal = Metal(0xffb048, 24., 0.69);
const PALE: Metal = Metal(0xffe5b5, 24., 0.71);
const VIOLET: Metal = Metal(0xb69cff, 24., 0.49);

struct Frame<'a> {
    mesh: &'a mut Mesh,
    pivot: Vec3,
    scale: f32,
    right: Vec3,
    face: Vec3,
}
impl Frame<'_> {
    fn rotate(&self, v: Vec3) -> Vec3 {
        self.right * v.x + Y * v.y + self.face * v.z
    }
    fn point(&self, p: Vec3) -> Vec3 {
        self.pivot + self.rotate(p) * self.scale
    }
    fn v(&mut self, p: Vec3, n: Vec3, finish: Metal) {
        let world = self.point(p);
        let normal = self.rotate(n);
        let Metal(rgb, style, emit) = finish;
        let c = vec3(
            ((rgb >> 16) & 255) as f32,
            ((rgb >> 8) & 255) as f32,
            (rgb & 255) as f32,
        ) / 255.;
        let c = if style == 20. || style == 18. {
            // Corrosion runs down from collars and sits under projecting
            // fittings. Exposed shoulders catch brighter rubbed highlights.
            let run = (world.x * 4.15 + world.z * 6.12 + (world.y * 1.9).cos()).sin();
            let patch = (world.z * 1.7 - world.x * 2.8 + world.y * 2.12 + 0.44 * run).cos();
            let salt = (0.19 + 0.27 * run + 0.30 * patch - 0.18 * n.y).clamp(0., 0.76);
            let patina = if style == 20. {
                vec3(0.22, 0.56, 0.49)
            } else {
                vec3(0.43, 0.24, 0.16)
            };
            c.lerp(patina, salt) * (0.87 + 0.13 * run + 0.09 * n.y + 0.115 * patch)
        } else {
            c
        };
        let shadow = 0.66 + 0.3 * (p.y * 0.54).clamp(0., 1.);
        self.mesh.v(world, normal, c, 4.25, shadow);
        self.mesh.motion([style, 0., 0., emit]);
    }
    // Join two consecutive rows of a surface of revolution.
    fn strip(&mut self, start: u32, n: u32) {
        for i in 0..n {
            let a = start + i;
            let b = start + (i + 1) % n;
            self.mesh.quad(a, b, b + n, a + n);
        }
    }
    // Closed turned section with bevelled end plates. The cap vertices
    // are split from the sidewall to keep the machined edge readable.
    fn drum(&mut self, a: Vec3, b: Vec3, r: f32, finish: Metal) {
        let axis = (b - a).normalize();
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let n = if r > 0.5 {
            36
        } else if r > 0.18 {
            22
        } else if r > 0.075 {
            12
        } else {
            7
        };
        let trim = (r * 0.118).min(a.distance(b) * 0.23);
        let rows = [
            (a, r - trim, -0.83),
            (a + axis * trim, r, -0.21),
            (b - axis * trim, r, 0.21),
            (b, r - trim, 0.83),
        ];
        for (j, (p, size, y)) in rows.into_iter().enumerate() {
            let first = self.mesh.vtx.len() as u32;
            for i in 0..n {
                let t = TAU * i as f32 / n as f32;
                let d = u * t.cos() + v * t.sin();
                self.v(p + d * size, (d + axis * y).normalize(), finish);
            }
            if j > 0 {
                self.strip(first - n, n)
            }
        }
        for (p, s) in [(a, -1.), (b, 1.)] {
            let first = self.mesh.vtx.len() as u32;
            for i in 0..n {
                let t = TAU * i as f32 / n as f32 * s;
                self.v(
                    p + (u * t.cos() + v * t.sin()) * (r - trim),
                    axis * s,
                    finish,
                );
            }
            for i in 1..n - 1 {
                self.mesh.tri(first, first + i, first + i + 1);
            }
        }
    }

    fn orb(&mut self, p: Vec3, r: f32, f: Metal) {
        let n = if r > 1. {
            48
        } else if r > 0.24 {
            20
        } else {
            10
        };
        let lat = n / 2;
        for j in 0..=lat {
            let a = TAU * 0.5 * (j as f32 / lat as f32 - 0.5);
            let first = self.mesh.vtx.len() as u32;
            for i in 0..n {
                let d = radial(TAU * i as f32 / n as f32) * a.cos() + Y * a.sin();
                self.v(p + d * r, d, f);
            }
            if j > 0 {
                self.strip(first - n, n)
            }
        }
    }

    fn ring(&mut self, p: Vec3, axis: Vec3, r: f32, wire: f32, f: Metal) {
        let steps = if r > 2. {
            96
        } else if r > 0.8 {
            64
        } else if r > 0.28 {
            28
        } else {
            16
        };
        let n = if wire > 0.11 { 12 } else { 6 };
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        // Sweep the wheel about its spindle. The central opening is real
        // open water, including in the triangle-based collision layer.
        for j in 0..=steps {
            let t = TAU * j as f32 / steps as f32;
            let d = u * t.cos() + v * t.sin();
            let first = self.mesh.vtx.len() as u32;
            for i in 0..n {
                let a = TAU * i as f32 / n as f32;
                let normal = d * a.cos() - axis * a.sin();
                self.v(p + d * r + normal * wire, normal, f);
            }
            if j > 0 {
                self.strip(first - n, n)
            }
        }
    }
    fn barnacle(&mut self, p: Vec3, axis: Vec3, r: f32) {
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let shell = Metal(0xc6af95, 30., 0.);
        let rim = Metal(0xf2e1bf, 30., 0.);
        let layers = [
            (-0.3, 1.08, DARK),
            (0.25, 0.95, shell),
            (0.96, 0.64, rim),
            (1.01, 0.45, shell),
            (0.42, 0.30, DARK),
            (0.34, 0., DARK),
        ];
        for (j, (h, w, tone)) in layers.into_iter().enumerate() {
            let first = self.mesh.vtx.len() as u32;
            for i in 0..10 {
                let a = TAU * i as f32 / 10.;
                let dir = u * a.cos() + v * a.sin();
                let tooth = if i % 2 == 0 { 1. } else { 0.86 };
                let normal = (axis * 0.62 + dir * if j < 3 { 1. } else { -1. }).normalize();
                self.v(
                    p + (dir * w * tooth + axis * h * (1.6 - 0.64 * tooth)) * r,
                    normal,
                    tone,
                );
            }
            if j > 0 {
                self.strip(first - 10, 10);
            }
        }
    }
    // A folded plate growing out of the corroded metal, with a returning
    // lip and a softly luminous band along the live growth margin.
    fn plate(&mut self, p: Vec3, face: Vec3, r: f32, phase: f32) {
        let u = face.cross(Y);
        let violet = Metal(0x775c9d, 22., 0.085);
        let pink = Metal(0xd798cb, 22., 0.16);
        let edge = Metal(0xffc8ea, 24., 0.49);
        let profile = [
            (0., 0., violet),
            (0.32, -0.038, violet),
            (0.82, 0.03, violet),
            (0.981, 0.18, pink),
            (1., 0.215, edge),
            (0.972, 0.24, edge),
            (0.93, 0.193, pink),
            (0.71, 0.095, violet),
            (0.34, 0.038, violet),
            (0., 0.071, violet),
        ];
        for (j, (reach, h, tone)) in profile.into_iter().enumerate() {
            let first = self.mesh.vtx.len() as u32;
            for i in 0..=20 {
                let a = 1.32 * (i as f32 / 10. - 1.);
                let d = face * a.cos() + u * a.sin();
                let undulation =
                    (a * 7.3 + phase).sin() * 0.13 + (a * 13.6 - 1.3 * phase).sin() * 0.04;
                let length = 1. + 0.1 * (a * 5.5 + phase).cos() + undulation;
                let normal =
                    (Y * if j < 5 { -1. } else { 1. } + d * (0.56 + undulation)).normalize();
                self.v(
                    p + r * (reach * d * length + Y * (h + reach * undulation + 0.24 * reach)),
                    normal,
                    tone,
                );
                if i > 0 && j > 0 {
                    let b = first + i;
                    self.mesh.quad(b - 22, b - 21, b, b - 1);
                }
            }
        }
    }
    fn reef(&mut self, rng: &mut Rng) {
        let angle = rng.range(0., TAU);
        for j in 0..4 {
            let t = angle + j as f32 * 2.4;
            for _ in 0..11 {
                let d = radial(t + rng.sym() * 0.33);
                let q = d * 1.053 + Y * rng.range(0.46, 0.74);
                self.barnacle(
                    q,
                    (d + Y * rng.range(-0.14, 0.59)).normalize(),
                    rng.range(0.044, 0.104),
                );
            }
            if j == 2 {
                continue;
            }
            for k in 0..4 {
                let d = radial(t + rng.sym() * 0.39);
                let height = 0.31 + 0.164 * k as f32;
                let start = if k == 0 {
                    0.89
                } else if k == 3 {
                    0.69
                } else {
                    0.98
                };
                self.plate(
                    d * start + Y * height,
                    d,
                    rng.range(0.48, 0.96) - 0.063 * k as f32,
                    rng.range(0., TAU),
                );
            }
        }
    }
    fn foundation(&mut self, rng: &mut Rng) {
        let bottom = (-0.47f32).min(
            (0..8)
                .map(|i| {
                    let q = self.point(radial(TAU * i as f32 / 8.) * 0.95);
                    (floor(q) - self.pivot.y) / self.scale
                })
                .fold(0f32, f32::min)
                - 0.14,
        );
        self.drum(Y * bottom, Y * 0.54, 0.96, DARK);
        self.drum(Y * 0.41, Y * 0.79, 1.07, BRONZE);
        self.drum(Y * 0.72, Y * 1.13, 0.74, VERDIGRIS);
        self.ring(Y * 0.93, Y, 0.755, 0.042, GOLD);
        for i in 0..6 {
            let a = TAU * (i as f32 + 0.5) / 6.;
            let d = radial(a);
            let x = d * rng.range(1.53, 1.87);
            // Project each independent foot onto this particular slope.
            let q = self.point(x);
            let at = x.with_y((floor(q) - self.pivot.y) / self.scale);
            self.drum(at - Y * 0.38, at + Y * 0.21, 0.28, COPPER);
            self.drum(at, at + Y * 0.28, 0.20, GOLD);
            self.drum(at + Y * 0.13, d * 0.56 + Y * 0.93, 0.145, VERDIGRIS);
            for side in [-1., 1.] {
                let point = d * 0.87 + side * d.cross(Y) * 0.19 + Y * 0.784;
                self.drum(point, point + Y * 0.086, 0.058, DARK);
            }
        }
    }

    fn hydrophone(&mut self, rng: &mut Rng) {
        // Taut bridle, short branch to each of three pressure lugs.
        let h = rng.range(7.32, 10.9);
        let center = Y * h;
        let join = center - Y * 3.48;
        self.drum(Y * 1.06, Y * 1.38, 0.36, BRONZE);
        self.drum(Y * 1.25, join, 0.071, DARK);
        self.drum(join - Y * 0.28, join + Y * 0.03, 0.17, BRONZE);
        self.orb(join, 0.19, GOLD);
        for j in 0..3 {
            let d = radial(TAU * j as f32 / 3.);
            let lug = center - Y * 1.50 + d * 1.34;
            self.drum(join, lug, 0.045, BRONZE);
            self.drum(lug, lug - d * 0.32, 0.134, COPPER);
            self.orb(lug, 0.135, AMBER);
        }

        // Portholes are distributed around the circumference so both
        // approaches to the mooring give a readable light pattern.
        self.orb(
            center,
            1.92,
            if rng.chance(0.5) { VERDIGRIS } else { COPPER },
        );
        let lamp = if rng.chance(0.5) { AMBER } else { TEAL };
        for side in [-1., 1.] {
            for (y, r, f) in [
                (0.75, 0.085, BRONZE),
                (0.89, 0.041, GOLD),
                (1.29, 0.09, VERDIGRIS),
                (1.39, 0.028, lamp),
            ] {
                let latitude = (1.92f32 * 1.92 - y * y).sqrt();
                self.ring(center + Y * (side * y), Y, latitude, r, f);
            }
        }
        let ports = if rng.chance(0.5) { 6 } else { 8 };
        for j in 0..ports {
            let d = radial(TAU * j as f32 / ports as f32);
            let u = d.cross(Y);
            let base = center + d * 1.98;
            self.drum(center + d * 1.78, base, 0.523, DARK);
            self.drum(base, base + d * 0.098, 0.472, BRONZE);
            self.drum(base + d * 0.097, base + d * 0.115, 0.397, GLASS);
            self.ring(base + d * 0.117, d, 0.387, 0.043, GOLD);
            self.drum(base + d * 0.11, base + d * 0.131, 0.329, lamp);
            for i in 0..8 {
                let a = TAU * i as f32 / 8.;
                self.orb(
                    base + d * 0.094 + (u * a.cos() + Y * a.sin()) * 0.451,
                    0.033,
                    GOLD,
                );
            }
            for cross in [-1., 1.] {
                let mid = base + d * 0.14 + u * cross * 0.145;
                self.drum(mid - Y * 0.35, mid + Y * 0.35, 0.027, DARK);
            }
            let bar = radial(TAU * (j as f32 + 0.5) / ports as f32) * 2.22 + center;
            for side in [-1., 1.] {
                self.drum(
                    bar + Y * side * 0.99,
                    center + (bar - center) * 0.56 + Y * side * 1.32,
                    0.083,
                    VERDIGRIS,
                );
            }
            self.drum(bar - Y * 1.02, bar + Y * 1.02, 0.062, BRONZE);
        }
        self.ring(center + Y * 0.91, Y, 2.22, 0.07, BRONZE);
        self.ring(center - Y * 0.91, Y, 2.22, 0.07, BRONZE);
        self.drum(center + Y * 1.72, center + Y * 2.12, 0.73, BRONZE);
        self.drum(center + Y * 2.07, center + Y * 2.55, 0.49, DARK);
        self.ring(center + Y * 2.33, Y, 0.492, 0.067, TEAL);
        self.orb(center + Y * 2.55, 0.307, PALE);
        for j in 0..4 {
            let d = radial(TAU * (j as f32 + 0.5) / 4.);
            let top = center + Y * rng.range(2.81, 3.53) + d * 1.06;
            self.drum(center + Y * 1.71 + d * 0.41, top, 0.036, BRONZE);
            self.orb(top, 0.095, TEAL);
        }
        // The leeward hoop gathers shells and thin flukes of violet coral.
        let a = rng.range(0., TAU);
        for k in 0..32 {
            let d = radial(a + rng.sym() * 0.60);
            self.barnacle(center + d * 2.22 - Y * 0.85, Y, rng.range(0.034, 0.087));
            if k % 9 == 0 {
                self.plate(
                    center + d * 2.22 - Y * 0.91,
                    d,
                    rng.range(0.32, 0.62),
                    a + k as f32,
                )
            }
        }
    }

    fn astrolabe(&mut self, rng: &mut Rng) {
        // A gimbal cast around a four-metre aperture. The tilted inner
        // circle is secured by trunnions at opposite points on the rim.
        let center = Y * 6.30;
        self.drum(Y * 1.04, Y * 1.96, 0.53, DARK);
        for (h, r) in [(1.13, 0.69), (1.41, 0.58), (1.64, 0.55), (1.89, 0.61)] {
            self.ring(Y * h, Y, r, 0.10, BRONZE)
        }
        self.drum(Y * 1.82, Y * 2.18, 0.68, VERDIGRIS);
        let lean = rng.range(0.69, 1.13) * if rng.chance(0.5) { -1. } else { 1. };
        let z = Vec3::Z;
        let x = Vec3::X;
        let axis = z * lean.cos() + Y * lean.sin();
        let up = axis.cross(x);
        let lamp = if rng.chance(0.5) { TEAL } else { VIOLET };
        self.ring(center, z, 4.26, 0.245, VERDIGRIS);
        for side in [-1., 1.] {
            self.ring(center + z * side * 0.19, z, 4.38, 0.072, GOLD);
            self.ring(center + z * side * 0.19, z, 4.12, 0.060, COPPER);
            self.ring(center + z * side * 0.24, z, 4.21, 0.024, lamp);
        }
        self.ring(center, z, 3.77, 0.073, BRONZE);
        self.ring(center, axis, 3.32, 0.13, GOLD);
        self.ring(center, axis, 3.06, 0.069, VERDIGRIS);
        self.ring(center, axis, 2.96, 0.032, lamp);
        for side in [-1., 1.] {
            let d = x * side;
            self.drum(center + d * 3.21, center + d * 4.71, 0.201, DARK);
            self.drum(center + d * 4.18, center + d * 4.64, 0.325, BRONZE);
            self.orb(center + d * 4.65, 0.204, AMBER);
            // Curved buttresses connect the foot to the rim.
            let mut prev = Y * 0.92;
            for j in 1..=14 {
                let t = j as f32 / 14.;
                let next = d * (3.05 * t) + Y * (0.92 + t * (0.22 + 2.21 * t));
                self.drum(prev, next, 0.14 - 0.043 * t, VERDIGRIS);
                prev = next;
            }
        }
        // Enamel minute indices, bronze hour pegs and the larger cardinal
        // lenses are visible from either face of the outer meridian.
        for j in 0..60 {
            let a = j as f32 * TAU / 60.;
            let d = x * a.sin() + Y * a.cos();
            if j % 15 == 0 {
                self.ring(center + d * 4.25, z, 0.343, 0.078, GOLD);
                self.orb(center + d * 4.25, 0.305, AMBER);
            }
            if j % 5 == 0 {
                self.drum(center + d * 3.72, center + d * 4.10, 0.089, BRONZE);
                self.orb(center + d * 3.78, 0.108, PALE);
            } else {
                let length = if j % 2 == 0 { 0.18 } else { 0.10 };
                self.drum(center + d * (4.07 - length), center + d * 4.08, 0.034, GOLD);
            }
        }
        let phase = rng.range(0., TAU);
        for j in 0..16 {
            let t = phase + TAU * j as f32 / 16.;
            let d = x * t.cos() + up * t.sin();
            self.drum(center + d * 3.06, center + d * 3.31, 0.048, BRONZE);
            if j % 2 == 0 {
                let moon = center + d * 3.17;
                self.ring(moon, axis, 0.21, 0.038, GOLD);
                self.orb(
                    moon,
                    0.18,
                    if j == 0 {
                        PALE
                    } else if j % 4 == 0 {
                        TEAL
                    } else {
                        GLASS
                    },
                );
            }
        }
        // Raised crown, connected with the upper meridian, carries the
        // illuminated north pointer well above the surrounding ledges.
        self.drum(Y * 10.62, Y * 11.21, 0.149, BRONZE);
        self.ring(Y * 11.55, z, 0.48, 0.069, BRONZE);
        self.orb(Y * 11.24, 0.132, PALE);
        for j in 0..4 {
            let t = rng.range(1.11, 2.81) * if j % 2 == 0 { 1. } else { -1. };
            for k in 0..15 {
                let a = t + rng.sym() * 0.115;
                let d = x * a.sin() + Y * a.cos();
                let q = center + d * 4.48;
                self.barnacle(q, d, rng.range(0.049, 0.134));
                if k % 6 == 0 {
                    let facing = (x * d.x.signum() + z * rng.sym() * 0.81).normalize();
                    self.plate(q - d * 0.08, facing, rng.range(0.32, 0.72), a + k as f32);
                }
            }
        }
    }
}
fn radial(t: f32) -> Vec3 {
    vec3(t.sin(), 0., t.cos())
}

pub(super) fn build(m: &mut Mesh, s: Site) {
    let face = radial(s.yaw);
    let mut frame = Frame {
        mesh: m,
        pivot: s.p,
        scale: s.scale,
        right: Y.cross(face),
        face,
    };
    let mut rng = Rng::new(((s.p.x.to_bits() as u64) << 32) | s.p.z.to_bits() as u64);
    frame.foundation(&mut rng);
    if s.key == 4 {
        frame.hydrophone(&mut rng)
    } else {
        frame.astrolabe(&mut rng)
    }
    frame.reef(&mut rng);
}

// Corroded lifting drum, torn hawsers and a few remaining storm lamps.
// Reuse the wreck's metal and glass finishes so the fragments look related.
pub(super) fn lost_gear(mesh: &mut Mesh, p: Vec3, face: Vec3, scale: f32, lamp: bool, salt: u64) {
    let mut f = Frame {
        mesh,
        pivot: p,
        scale,
        right: Y.cross(face),
        face,
    };
    let mut rand = Rng::new(salt ^ 0x62726f6b656e);
    let rope = Metal(0x805840, 30., 0.);
    let steel = Metal(0x667371, 18., 0.);
    if lamp {
        let base = vec3(0., 0.09, 0.);
        f.drum(-Y * 0.29, base, 0.304, DARK);
        f.ring(base, Y, 0.285, 0.042, VERDIGRIS);
        let lean = vec3(rand.sym() * 0.15, 1., rand.sym() * 0.16).normalize();
        let top = base + lean * rand.range(0.85, 1.11);
        f.drum(base, top, 0.061, VERDIGRIS);
        for j in 0..6 {
            let d = radial(j as f32 * TAU / 6.);
            f.orb(base + d * 0.22, 0.033, BRONZE);
            f.ring(
                base + lean * (0.07 + j as f32 * 0.039),
                lean,
                0.075,
                0.022,
                rope,
            );
        }
        let a = lean.any_orthonormal_vector();
        let b = a.cross(lean);
        let housing = top + lean * 0.19;
        f.drum(top - lean * 0.046, top + lean * 0.04, 0.216, BRONZE);
        f.drum(top + lean * 0.04, top + lean * 0.358, 0.153, AMBER);
        f.drum(top + lean * 0.343, top + lean * 0.411, 0.23, VERDIGRIS);
        f.orb(top + lean * 0.381, 0.14, BRONZE);
        f.ring(top + lean * 0.53, a, 0.084, 0.017, GOLD);
        for k in 0..6 {
            let ang = k as f32 * TAU / 6.;
            let edge = (a * ang.cos() + b * ang.sin()) * 0.181;
            f.drum(top + edge, top + edge + lean * 0.38, 0.014, DARK);
            f.ring(
                top + lean * (0.062 + 0.05 * k as f32),
                lean,
                0.154,
                0.008,
                PALE,
            );
        }
        for q in [
            base,
            base + lean * 0.39,
            base + lean * 0.77,
            housing,
            top + lean * 0.42,
        ] {
            f.mesh.block(
                f.point(q),
                scale
                    * if q == base {
                        0.31
                    } else if q == housing {
                        0.245
                    } else {
                        0.19
                    },
            );
        }
    } else {
        let axle = vec3(rand.sym() * 0.49, rand.sym() * 0.23, 1.).normalize();
        let hub = Y * rand.range(0.12, 0.24);
        f.drum(hub - axle * 0.47, hub + axle * 0.47, 0.074, steel);
        f.drum(hub - axle * 0.30, hub + axle * 0.30, 0.181, DARK);
        for k in [-1., 1.] {
            let cap = hub + axle * (k * 0.294);
            f.drum(cap - axle * 0.023, cap + axle * 0.023, 0.292, COPPER);
            f.ring(cap, axle, 0.29, 0.019, GOLD);
            f.ring(cap + axle * (k * 0.031), axle, 0.114, 0.025, VERDIGRIS);
            f.mesh.block(f.point(cap), scale * 0.31);
        }
        for k in 0..10 {
            f.ring(
                hub + axle * (0.049 * k as f32 - 0.224),
                axle,
                0.197 + 0.012 * rand.sym(),
                0.027,
                rope,
            );
        }
        f.mesh.block(f.point(hub), scale * 0.24);
        let mut at = hub + Y * 0.214;
        for n in 0..6 {
            let t = n as f32 / 5.;
            let q = vec3(
                0.11 + t * 0.394,
                hub.y + 0.21 - t * t * (hub.y + 0.268),
                -0.21 * t,
            );
            f.drum(at, q, 0.025, rope);
            at = q;
        }
        for k in 0..8 {
            let edge = vec3(rand.sym() * 0.6, 1., 0.).normalize();
            f.barnacle(
                hub + axle * (k as f32 * 0.039 - 0.18) + edge * 0.206,
                edge,
                rand.range(0.029, 0.062),
            );
        }
    }
}
