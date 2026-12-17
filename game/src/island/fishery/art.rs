//! Reef gear, floats and the active hand line. Coordinates are metres,
//! facing +Z. Placed gear and the placement ghost use the same meshes.
use super::*;
use std::f32::consts::TAU;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;
const OAK: f32 = 34.;
const TWIST: f32 = 35.;
const CLAY: f32 = 105.;
const BRASS: f32 = 106.;
const LIGHT: f32 = 110.;
const DARK: Vec3 = vec3(0.138, 0.051, 0.018);
const TEAK: Vec3 = vec3(0.447, 0.179, 0.073);
const BAMBOO: Vec3 = vec3(0.655, 0.368, 0.124);
const TWINE: Vec3 = vec3(0.767, 0.544, 0.286);
const INK: Vec3 = vec3(0.038, 0.096, 0.107);
const AQUA: Vec3 = vec3(0.013, 0.437, 0.414);
const PALE: Vec3 = vec3(0.882, 0.838, 0.587);
const RUST: Vec3 = vec3(0.839, 0.246, 0.083);
const TIN: Vec3 = vec3(0.526, 0.629, 0.658);
const GOLD: Vec3 = vec3(0.933, 0.516, 0.127);
fn radial(v: f32) -> Vec3 {
    let (s, c) = (TAU * v).sin_cos();
    vec3(s, 0., c)
}
fn axes(d: Vec3) -> (Vec3, Vec3) {
    let x = (if d.y.abs() > 0.985 { Z } else { Y }).cross(d).normalize();
    (x, d.cross(x))
}
struct Rig<'a> {
    m: &'a mut Mesh,
}
impl Rig<'_> {
    fn point(&mut self, p: Vec3, n: Vec3, dye: Vec3, mat: f32, u: f32, w: f32) -> u32 {
        let v = if matches!(mat, OAK | TWIST) {
            self.m.v(p, n, dye, 4.25, 0.97)
        } else {
            self.m.v(p, n, dye, mat, 0.96)
        };
        self.m.motion([mat, 64. + u, w, p.y]);
        v
    }
    fn pipe(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, dye: Vec3, mat: f32, n: u32) {
        let len = a.distance(b);
        if len < 0.00001 {
            return;
        }
        let d = (b - a) / len;
        let (x, y) = axes(d);
        let base = self.m.vtx.len() as u32;
        for i in 0..n {
            let theta = TAU * i as f32 / n as f32;
            let q = x * theta.cos() + y * theta.sin();
            let n = (q + d * ((r - s) / len)).normalize();
            self.point(a + q * r, n, dye * 0.94, mat, 0., theta * r);
            self.point(b + q * s, n, dye, mat, len, theta * s);
        }
        for i in 0..n {
            let j = base + 2 * i;
            let k = base + 2 * ((i + 1) % n);
            self.m.quad(j, k, k + 1, j + 1);
            if i > 1 {
                self.m.tri(base, j, j - 2);
                self.m.tri(base + 1, j - 1, j + 1);
            }
        }
    }
    fn line(&mut self, a: Vec3, b: Vec3, r: f32, col: Vec3) {
        self.pipe(a, b, r, r, col, TWIST, 4)
    }
    fn pole(&mut self, a: Vec3, b: Vec3, r: f32, col: Vec3) {
        self.pipe(a, b, r, r * 0.95, col, OAK, 9)
    }
    fn plate(&mut self, q: [Vec3; 4], dye: Vec3, mat: f32) {
        let n = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Y);
        let j = self.m.vtx.len() as u32;
        for (p, u, v) in [
            (q[0], 0., 0.),
            (q[1], 1., 0.),
            (q[2], 1., 1.),
            (q[3], 0., 1.),
        ] {
            self.point(
                p,
                n,
                dye,
                mat,
                u * q[0].distance(q[1]),
                v * q[0].distance(q[3]),
            );
        }
        self.m.quad(j, j + 1, j + 2, j + 3);
    }
    fn plank(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, dye: Vec3) {
        let d = (b - a).normalize_or(Z);
        let (x, y) = axes(d);
        let (x, y) = (x * w * 0.50, y * h * 0.50);
        let q = [-x - y, x - y, x + y, y - x];
        for i in 0..4 {
            let (l, r) = (q[i], q[(i + 1) % 4]);
            self.plate(
                [a + l, a + r, b + r, b + l],
                dye * (0.88 + 0.12 * (i % 2) as f32),
                OAK,
            )
        }
        self.plate(q.map(|u| b + u), dye * 0.8, OAK);
        self.plate([a + q[3], a + q[2], a + q[1], a + q[0]], dye * 0.8, OAK);
    }
    fn round(&mut self, p: Vec3, r: Vec3, col: Vec3, mat: f32) {
        let base = self.m.vtx.len() as u32;
        self.point(p + Y * r.y, Y, col, mat, 0., 0.);
        for i in 1..5 {
            let (u, v) = (i as f32 * TAU / 10.).sin_cos();
            for j in 0..9 {
                let dir = radial(j as f32 / 9.) * u + Y * v;
                self.point(
                    p + r * dir,
                    (dir / r).normalize(),
                    col * (0.9 + 0.1 * v),
                    mat,
                    u,
                    v,
                );
            }
        }
        let last = self.point(p - Y * r.y, -Y, col * 0.78, mat, 0., 0.);
        for j in 0..9 {
            let a = base + 1 + j;
            let b = base + 1 + (j + 1) % 9;
            self.m.tri(base, a, b);
            for i in [0, 9, 18] {
                self.m.quad(a + i, a + i + 9, b + i + 9, b + i)
            }
            self.m.tri(last, b + 27, a + 27);
        }
    }
    fn wrap(&mut self, p: Vec3, r: f32) {
        for i in -1..=1 {
            let q = p + Y * (i as f32 * 0.023);
            self.pipe(
                q - Y * 0.011,
                q + Y * 0.011,
                r,
                r,
                TWINE * (1. - i as f32 * 0.085),
                TWIST,
                9,
            );
        }
    }
    fn ring(&mut self, p: Vec3, r: f32, w: f32, dye: Vec3) {
        for i in 0..16 {
            self.line(
                p + radial(i as f32 / 16.) * r,
                p + radial((i + 1) as f32 / 16.) * r,
                w,
                dye,
            );
        }
    }
    fn buoy(&mut self, p: Vec3, on: bool, alpha: f32) {
        self.round(p, vec3(0.098, 0.112, 0.098) * alpha, RUST, CLAY);
        self.pipe(
            p - Y * (0.019 * alpha),
            p + Y * (0.026 * alpha),
            0.100 * alpha,
            0.099 * alpha,
            PALE,
            CLAY,
            10,
        );
        self.pole(
            p + Y * (0.06 * alpha),
            p + Y * (0.23 * alpha),
            0.015 * alpha,
            DARK,
        );
        let dye = if on {
            vec3(0.4, 3.2, 2.4)
        } else {
            vec3(2.6, 0.81, 0.16)
        };
        self.round(
            p + Y * (0.232 * alpha),
            vec3(0.037, 0.096, 0.037) * alpha,
            dye,
            LIGHT,
        );
    }
    fn lattice(&mut self, a: Vec3, b: Vec3, drop: f32, n: u32, dye: Vec3) {
        let gap = Y * drop;
        for j in 0..n {
            let l = a.lerp(b, j as f32 / n as f32);
            let r = a.lerp(b, (j + 1) as f32 / n as f32);
            let o = (l + r) * 0.5;
            for k in 0..3 {
                let p = gap * (k as f32 / 3.);
                let q = p + gap / 3.;
                for v in [l, r] {
                    self.line(v - p, o - (p + q) * 0.5, 0.006, dye);
                    self.line(o - (p + q) * 0.5, v - q, 0.006, dye * 0.91);
                }
            }
        }
        self.line(a, b, 0.021, TWINE);
        self.line(a - gap, b - gap, 0.019, INK);
    }
    fn trap(&mut self, t: f32) {
        let p = Y * (-0.57 + 0.045 * (t * 1.7).sin());
        for i in 0..20 {
            let v = radial(i as f32 / 20.);
            let col = if i % 2 == 0 { BAMBOO } else { TEAK };
            self.pole(p + v * 0.47 - Y * 0.3, p + v * 0.405 + Y * 0.17, 0.018, col);
            self.pole(
                p + v * 0.405 + Y * 0.17,
                p + v * 0.165 + Y * 0.33,
                0.015,
                col,
            );
            self.pole(
                p + v * 0.165 + Y * 0.33,
                p + v * 0.082 + Y * 0.11,
                0.011,
                col,
            );
            if i % 5 == 0 {
                self.line(p + v * 0.42 + Y * 0.16, Y * 0.067, 0.010, TWINE);
            }
        }
        for j in 0..6 {
            self.ring(
                p + Y * (-0.29 + 0.09 * j as f32),
                0.467 - 0.012 * j as f32,
                0.012,
                if j % 2 == 0 { TWINE } else { TEAK },
            );
        }
        self.ring(p + Y * 0.33, 0.159, 0.023, RUST);
        self.buoy(Y * (0.11 + 0.038 * t.sin()), false, 1.);
    }
    fn corral(&mut self) {
        for s in [-1., 1.] {
            for i in 0..9 {
                let z = i as f32 * 0.217 - 0.86;
                let p = vec3(s * (0.71 - 0.18 * z), 0., z);
                let h = 0.30 + (i as f32 * 0.72).cos() * 0.072;
                self.pole(
                    p - Y * 1.02,
                    p + Y * h,
                    0.057,
                    if i % 2 == 0 { TEAK } else { BAMBOO },
                );
                if i % 4 == 0 {
                    self.wrap(p + Y * (h - 0.08), 0.067)
                }
                if i > 0 {
                    let q = p + vec3(0.18 * s, 0., -1.) * 0.217;
                    self.line(q + Y * 0.16, p + Y * 0.16, 0.019, TWINE);
                    self.line(q - Y * 0.46, p - Y * 0.46, 0.015, TWINE);
                }
            }
            self.lattice(
                vec3(s * 0.55, 0.17, 0.86),
                vec3(0., 0.17, 0.86),
                0.94,
                3,
                TWINE,
            );
            self.lattice(
                vec3(s * 0.865, 0.17, -0.86),
                vec3(s * 0.22, 0.17, -0.26),
                0.96,
                4,
                TWINE,
            );
        }
    }
    fn net(&mut self, t: f32) {
        let middle = Y * (-0.295 + (1.72 * t).sin() * 0.05);
        for i in 0..4 {
            let v = radial(0.125 + 0.25 * i as f32);
            let u = radial(0.375 + 0.25 * i as f32);
            self.lattice(middle + v * 1.1, middle + u * 1.1, 0.56, 6, AQUA);
            self.pole(middle + v * 1.1, middle + u * 1.1, 0.032, BAMBOO);
            self.line(middle + v * 1.1, Y * 1.17, 0.012, TWINE);
            self.buoy(v * 0.98 + Y * 0.09, false, 0.71);
            self.line(middle + v * 0.98, v * 0.98, 0.016, TWINE);
        }
        for i in -4..=4 {
            let q = middle - Y * 0.56;
            for (u, v) in [(X, Z), (Z, X)] {
                let h = q + v * (i as f32 * 0.18);
                self.line(h - u * 0.76, h + u * 0.76, 0.009, INK);
            }
        }
        self.pole(vec3(0., -1.04, -0.86), vec3(0., 1.42, -0.86), 0.069, TEAK);
        self.pole(vec3(0., 1.38, -0.86), Y * 1.25, 0.052, BAMBOO);
        self.line(Y * 1.16, Y * 1.28, 0.031, GOLD);
        self.wrap(vec3(0., 1.31, -0.86), 0.077);
    }

    fn legs(&mut self, x: f32, z: f32, h: f32) {
        for sign in [-1., 1.] {
            for d in [-1., 1.] {
                let p = X * sign * x + Z * d * z;
                self.pole(p, p + Y * h, 0.057, TEAK);
                self.wrap(p + Y * (h - 0.10), 0.063);
            }
            let q = Z * sign * z;
            self.plank(
                q + Y * 0.21 - X * x,
                q + Y * 0.21 + X * x,
                0.066,
                0.093,
                BAMBOO,
            );
        }
    }
    fn frame(&mut self) {
        self.legs(0.456, 0.19, 1.16);
        self.plank(
            vec3(-0.58, 1.16, 0.),
            vec3(0.58, 1.16, 0.),
            0.474,
            0.082,
            TEAK,
        );
        for s in [-1., 1.] {
            let p = vec3(0.34 * s, 1.13, -0.23);
            let q = p + vec3(0., 0.61, 0.84);
            self.pole(p, q, 0.027, BAMBOO);
            self.line(q, q - Y * 0.47, 0.005, PALE);
            self.buoy(q - Y * 0.62, false, 0.6);
        }
        let p = Y * 0.79;
        self.pipe(p - X * 0.31, p + X * 0.31, 0.132, 0.132, TWINE, TWIST, 14);
        for s in [-1., 1.] {
            self.pipe(
                p + X * (s * 0.302),
                p + X * (s * 0.36),
                0.209,
                0.209,
                INK,
                BRASS,
                18,
            );
            self.pipe(
                p + X * (s * 0.35),
                p + X * (s * 0.54),
                0.047,
                0.047,
                GOLD,
                BRASS,
                8,
            );
            let q = p + X * s * 0.184;
            self.pipe(q, q + X * 0.050, 0.138, 0.14, AQUA, TWIST, 16);
        }
    }
    // Fold a blade along its midrib. The two margins undulate out of phase,
    // so the silhouette changes with the current as well as the centreline.
    fn blade(&mut self, p: Vec3, reach: Vec3, spread: Vec3, width: f32, phase: f32, dye: Vec3) {
        let d = reach.normalize_or(-Y);
        let n = d.cross(spread).normalize_or(Z);
        let across = n.cross(d).normalize_or(X);
        let base = self.m.vtx.len() as u32;
        for i in 0..=10 {
            let u = i as f32 * 0.1;
            let arch = (u * std::f32::consts::PI).sin().max(0.);
            let w = width * (0.064 + 0.936 * arch.sqrt()) * (1. - 0.22 * u);
            let mid = p
                + reach * u
                + n * (width * (0.42 * (u * 8.4 + phase).sin() * u + 0.64 * arch))
                + across * (width * 0.50 * arch * (phase + u * 4.3).sin());
            for j in -1..=1 {
                let s = j as f32;
                let ripple = (phase + u * 21. + 1.2 * s).sin();
                let v = mid
                    + across * (w * s * (1. + 0.095 * ripple))
                    + n * (w * s.abs() * (0.39 + 0.23 * ripple));
                let nn = (n - across * s * (0.39 + 0.23 * ripple)).normalize();
                let color = if j == 0 {
                    dye.lerp(TWINE, 0.29)
                } else {
                    dye * (0.87 + 0.20 * ripple)
                };
                self.point(v, nn, color * (0.65 + u * 0.53), CLAY, u, s);
            }
            if i > 0 {
                for j in 0..2 {
                    let a = base + 3 * i + j;
                    self.m.quad(a - 3, a, a + 1, a - 2);
                    self.m.quad(a - 2, a + 1, a, a - 3);
                }
            }
        }
    }
    fn mussel(&mut self, p: Vec3, sign: f32, phase: f32) {
        let base = self.m.vtx.len() as u32;
        let down = vec3(0.44 * sign, -1., 0.30 * phase.sin()).normalize();
        let x = down.cross(Z).normalize();
        let z = down.cross(x);
        let tone = INK.lerp(vec3(0.15, 0.09, 0.27), 0.44 + 0.33 * phase.cos());
        let shape = [0.08, 0.39, 0.66, 0.85, 1., 0.94, 0.61, 0.06];
        for (row, &r) in shape.iter().enumerate() {
            let u = row as f32 / 7.;
            let center = p + down * (0.205 * u);
            for j in 0..12 {
                let (s, c) = (TAU * j as f32 / 12.).sin_cos();
                let v = center + (x * c * 0.066 + z * s * 0.041) * r;
                let n = (x * c + z * s * 1.5 + down * (u - 0.49) * 1.37).normalize();
                let ring = if j % 6 == 0 {
                    tone.lerp(GOLD, 0.66)
                } else if row == 5 {
                    tone.lerp(AQUA, 0.37)
                } else if row == 6 {
                    tone.lerp(TIN, 0.25)
                } else {
                    tone * (1. + 0.28 * (j % 2) as f32)
                };
                self.point(v, n, ring, BRASS, u, s);
                if row > 0 {
                    let a = base + row as u32 * 12 + j;
                    let b = base + row as u32 * 12 + (j + 1) % 12;
                    self.m.quad(a - 12, b - 12, b, a);
                }
            }
        }
    }
    fn string(&mut self, k: usize, t: f32) {
        let p = Y * (0.075 + 0.026 * (1.72 * t).sin());
        for s in [-1., 1.] {
            self.buoy(p + X * s * 0.755, false, 0.94);
            self.line(X * s * 0.755 - Y * 0.93, p + X * s * 0.755, 0.016, TWINE);
        }
        self.line(p - X * 0.755, p + X * 0.755, 0.028, BAMBOO);
        for i in 0..5 {
            let h = i as f32;
            let q = p + X * (h - 2.) * 0.302;
            let s = 0.15 * (t * 1.44 + h * 0.77).sin();
            self.line(q, q + vec3(0., -0.945, s), 0.013, TWINE);
            for j in 0..5 {
                let u = j as f32 * 0.19 + 0.085;
                let end = q + vec3(0., -u, s * u);
                let sign = if (j + i) % 2 == 0 { 1. } else { -1. };
                let phase = h * 0.91 + j as f32 * 1.33;
                if k == 295 {
                    self.mussel(end, sign, phase + 0.74 * t);
                } else {
                    let sweep = 0.17 * (t * 1.18 + phase).cos();
                    let dye = vec3(0.14, 0.43, 0.06)
                        .lerp(vec3(0.43, 0.49, 0.06), 0.47 + 0.45 * phase.cos());
                    self.blade(
                        end,
                        vec3(0.17 * sign, 0.12 + 0.06 * phase.sin(), sweep),
                        Y,
                        0.058,
                        phase + t,
                        dye,
                    );
                    self.blade(
                        end,
                        vec3(-0.083 * sign, 0.193, -0.62 * sweep),
                        X,
                        0.036,
                        phase - t * 1.2,
                        dye * 0.68,
                    );
                }
            }
        }
    }
    fn nursery(&mut self) {
        for i in 0..6 {
            let u = radial(i as f32 / 6.);
            let v = radial((i + 1) as f32 / 6.);
            self.pole(u * 0.86 - Y * 1., u * 0.86 + Y * 0.29, 0.054, TEAK);
            self.wrap(u * 0.86 + Y * 0.18, 0.065);
            self.lattice(u * 0.86 + Y * 0.08, v * 0.86 + Y * 0.08, 0.72, 4, TWINE);
            self.buoy(u * 0.75 + Y * 0.07, true, 0.77);
            for a in 0..3 {
                let p = u * (0.31 + a as f32 * 0.14) - Y * 0.67;
                self.pole(p, p + u * 0.032 + Y * 0.23, 0.032, AQUA);
                self.pole(p + Y * 0.104, p + v * 0.12 + Y * 0.28, 0.018, PALE);
            }
        }
    }
    fn table(&mut self, k: usize) {
        let (w, d, h) = if k == 298 {
            (0.702, 0.226, 1.44)
        } else if k == 294 {
            (0.48, 0.295, 0.34)
        } else {
            (0.72, 0.33, 0.79)
        };
        self.legs(w, d, h);
        if k == 298 {
            for sign in [-1., 1.] {
                let q = Y * h + Z * sign * d;
                self.pole(q - X * (w + 0.09), q + X * (w + 0.09), 0.045, BAMBOO);
                for i in -2..=2 {
                    let p = q + X * (i as f32 * 0.243);
                    let phase = i as f32 * 1.356 + sign;
                    for j in [-1., 1.] {
                        let f = phase + j * 0.74;
                        let reach = vec3(
                            0.064 * f.sin(),
                            -0.71 - 0.20 * f.cos() - 0.14 * j,
                            0.024 * j,
                        );
                        let dye = if j > 0. {
                            vec3(0.35, 0.37, 0.045)
                        } else {
                            vec3(0.074, 0.24, 0.08)
                        };
                        self.blade(p + Z * j * 0.041, reach, X, 0.096, f, dye);
                    }
                    self.line(p - p.signum() * 0.03, p + Y * 0.085, 0.025, RUST);
                }
            }
            return;
        }
        let y = if k == 294 { 0.069 } else { h + 0.023 };
        for j in 0..5 {
            let q = Y * y + Z * ((j as f32 - 2.) * d * 0.4);
            self.plank(
                q - X * w,
                q + X * w,
                d * 0.388,
                0.073,
                BAMBOO * (0.77 + 0.05 * j as f32),
            )
        }
        for s in [-1., 1.] {
            let width = if k == 294 { 0.262 } else { 0.121 };
            let q = Y * (y + 0.022 + 0.5 * width);
            self.plank(
                q - X * w + Z * d * s,
                q + X * w + Z * d * s,
                0.051,
                width,
                AQUA,
            );
            self.plank(
                q + X * w * s - Z * d,
                q + X * w * s + Z * d,
                0.051,
                width,
                TEAK,
            );
        }
        if k == 294 {
            for i in 0..8 {
                let q = Y * 0.284 + X * (i as f32 - 3.5) * 0.099;
                self.round(
                    q,
                    vec3(0.052, 0.081, 0.164),
                    if i % 2 == 0 { RUST } else { TWINE },
                    CLAY,
                )
            }
            for j in 0..4 {
                let a = vec3(0., 0.413, -0.28 + j as f32 * 0.058);
                self.plank(a - X * w, a + X * w, 0.057, 0.049, BAMBOO);
            }
        } else {
            for i in 0..3 {
                self.fish(
                    vec3(-0.435 + i as f32 * 0.408, y + 0.102, 0.),
                    i,
                    0.76,
                    0.,
                    0.,
                    true,
                )
            }
        }
    }
    fn fish(&mut self, p: Vec3, i: usize, r: f32, yaw: f32, twist: f32, landed: bool) {
        let begin = self.m.vtx.len();
        let dye = [TIN, AQUA, RUST][i % 3];
        let trim = [GOLD, vec3(0.29, 0.69, 0.84), vec3(0.84, 0.166, 0.055)][i % 3];
        let h = [0.104, 0.076, 0.095][i % 3];
        // Taper the body toward a slender caudal peduncle. Lateral stripe and
        // countershading both follow the actual section of each fish.
        let stations = [
            (-0.214, 0.15),
            (-0.188, 0.22),
            (-0.133, 0.43),
            (-0.070, 0.76),
            (0., 0.95),
            (0.065, 1.),
            (0.12, 0.87),
            (0.173, 0.54),
            (0.214, 0.19),
            (0.229, 0.035),
        ];
        for (index, &(z, w)) in stations.iter().enumerate() {
            let base = self.m.vtx.len() as u32;
            for j in 0..16 {
                let (s, c) = (j as f32 * TAU / 16.).sin_cos();
                let v = vec3(c * 0.057 * w, s * h * w, z);
                let slope = 0.075
                    * (stations[index.saturating_sub(1)].1 - stations[(index + 1).min(9)].1)
                    / (stations[(index + 1).min(9)].0 - stations[index.saturating_sub(1)].0);
                let n = vec3(c * 1.32, s, slope).normalize();
                let col = if (j == 0 || j == 8) && index < 7 {
                    trim
                } else if s > 0. {
                    dye.lerp(INK, s * 0.72)
                } else {
                    dye.lerp(PALE, -s * 0.82)
                };
                self.point(v, n, col, BRASS, z, s);
                if index > 0 {
                    let a = base + j;
                    let b = base + (j + 1) % 16;
                    self.m.quad(a - 16, b - 16, b, a);
                }
            }
        }
        let mut foil = |q: [Vec3; 4], color: Vec3| {
            self.plate(q, color, BRASS);
            self.plate([q[3], q[2], q[1], q[0]], color * 0.89, BRASS);
        };
        for s in [-1., 1.] {
            foil(
                [
                    vec3(0., s * 0.016, -0.19),
                    vec3(0., s * 0.091, -0.313),
                    vec3(0., s * 0.032, -0.279),
                    vec3(0., 0., -0.248),
                ],
                trim,
            );
            foil(
                [
                    vec3(s * 0.042, -0.023, 0.09),
                    vec3(s * 0.103, -0.058, -0.045),
                    vec3(s * 0.096, -0.014, -0.063),
                    vec3(s * 0.042, 0.014, 0.069),
                ],
                dye,
            );
        }
        foil(
            [
                vec3(0., h * 0.7, 0.073),
                vec3(0., h * 1.45, 0.),
                vec3(0., h * 0.96, -0.104),
                vec3(0., h * 0.26, -0.15),
            ],
            trim,
        );
        for s in [-1., 1.] {
            let q = vec3(s * 0.041, 0.021, 0.142);
            self.round(q, Vec3::splat(0.022), GOLD, BRASS);
            self.round(q + X * s * 0.008, Vec3::splat(0.018), INK * 0.34, BRASS);
            self.round(
                q + vec3(s * 0.026, 0.005, 0.005),
                Vec3::splat(0.006),
                PALE,
                LIGHT,
            );
        }
        let rot = glam::Mat3::from_rotation_y(yaw)
            * glam::Mat3::from_rotation_x(if landed { 0. } else { -0.38 + twist * 0.5 })
            * glam::Mat3::from_rotation_z(if landed { 1.57 } else { twist * 0.52 });
        for v in &mut self.m.vtx[begin..] {
            let mut q = Vec3::from(v.p);
            q.x += twist * (-q.z).max(0.).powi(2) * 1.12;
            v.p = (p + rot * q * r).to_array();
            v.n = (rot * Vec3::from(v.n)).to_array();
        }
    }
    fn rod(&mut self, b: Bow, c: Camera, tension: f32) -> Vec3 {
        let right = b.heading.cross(Y);
        let base = b.seat - b.heading * 0.29 + right * 0.17;
        let start = base.with_y(0.34 + wave(base.x, base.z, c.t, c.rain) * 0.61);
        let aim = (b.heading * 0.53 + right * 0.84).normalize();
        let rod = |u: f32| {
            start
                + aim * (0.79 * u + 0.60 * u * u)
                + Y * (2.54 * u - (0.76 + tension * 0.39) * u * u)
        };
        self.pipe(rod(0.), rod(0.22), 0.071, 0.062, DARK, OAK, 9);
        let dir = Y.cross(aim);
        let axle = rod(0.168);
        self.pipe(
            axle - dir * 0.066,
            axle + dir * 0.066,
            0.108,
            0.108,
            TWINE,
            TWIST,
            12,
        );
        for s in [-1., 1.] {
            self.pipe(
                axle + dir * s * 0.056,
                axle + dir * s * 0.078,
                0.132,
                0.132,
                GOLD,
                BRASS,
                12,
            );
            self.pipe(
                axle + dir * s * 0.075,
                axle + dir * s * 0.089,
                0.067,
                0.067,
                INK,
                BRASS,
                12,
            );
        }
        for j in 0..9 {
            let u = j as f32 * 0.087 + 0.217;
            let r = 0.035 - 0.021 * u;
            self.pipe(rod(u), rod(u + 0.087), r, r - 0.0017, BAMBOO, OAK, 8);
            if j % 2 == 0 {
                self.pipe(rod(u), rod(u + 0.015), r + 0.009, r + 0.009, AQUA, TWIST, 9);
            }
        }
        rod(1.)
    }
}
pub(in crate::island) fn size(k: usize) -> Vec3 {
    match k {
        290 => vec3(0.51, 0.50, 0.51),
        291 => vec3(0.94, 0.41, 0.94),
        292 => vec3(0.90, 1.46, 0.95),
        293 => vec3(0.60, 1.82, 0.70),
        294 => vec3(0.57, 0.45, 0.387),
        295 | 296 => vec3(0.87, 0.42, 0.36),
        297 => vec3(0.954, 0.37, 0.954),
        298 => vec3(0.85, 1.56, 0.45),
        299 => vec3(0.8, 1.07, 0.40),
        _ => O,
    }
}
pub(in crate::island) fn model(m: &mut Mesh, k: usize, p: Vec3, side: Vec3, t: f32) {
    let start = m.vtx.len();
    let mut a = Rig { m };
    match k {
        290 => a.trap(t),
        291 => a.corral(),
        292 => a.net(t),
        293 => a.frame(),
        294 | 298 | 299 => a.table(k),
        295 | 296 => a.string(k, t),
        297 => a.nursery(),
        _ => return,
    }
    let side = side.with_y(0.).normalize_or(Z);
    let right = Y.cross(side);
    for v in &mut m.vtx[start..] {
        let local = |[x, y, z]: [f32; 3]| right * x + Y * y + side * z;
        v.p = (p + local(v.p)).to_array();
        v.n = local(v.n).to_array();
    }
}
pub(in crate::island) fn draw(m: &mut Mesh, c: Camera) {
    let (line, fx, alarm) = COAST.with_borrow(|b| (b.line, b.flash, b.alarm));
    if line.is_none() && fx.is_none() {
        return;
    }
    let mut a = Rig { m };
    if let Some(f) = line {
        let on = f.age >= f.bite;
        let dip = if on {
            0.063 + 0.091 * (f.age * 11.).sin()
        } else {
            0.
        };
        let u = (f.age / 0.47).min(1.);
        let p = f
            .target
            .with_y(wave(f.target.x, f.target.z, c.t, c.rain) + 0.070 - dip);
        let tension = if on {
            0.67 + 0.29 * (f.age * 13.).sin()
        } else {
            -0.47 * (1. - u)
        };
        let origin = f.bow.map_or(f.origin, |b| a.rod(b, c, tension));
        let tip = origin.lerp(p, u) + Y * ((std::f32::consts::PI * u).sin() * 1.54);
        let mut l = origin;
        for j in 1..=12 {
            let d = j as f32 / 12.;
            let t = origin.lerp(tip, d) - Y * 0.36 * u * d * (1. - d);
            a.line(l, t, 0.010, PALE);
            l = t;
        }
        a.buoy(tip, on, 1.28);
        if u >= 1. {
            for i in 0..2 {
                let t = (f.age * if on { 1.8 } else { 0.76 } + i as f32 * 0.5).fract();
                let r = 0.27 + t * if on { 0.87 } else { 0.46 };
                for h in 0..26 {
                    let vec = |q: f32| {
                        let v = p + radial(q / 26.) * r;
                        v.with_y(wave(v.x, v.z, c.t, c.rain) + 0.039)
                    };
                    if h % 6 != 0 {
                        a.pipe(
                            vec(h as f32),
                            vec(h as f32 + 0.97),
                            0.019 * (1. - t),
                            0.019 * (1. - t),
                            if alarm > 0. {
                                RUST
                            } else if on {
                                vec3(0.31, 2.9, 2.5)
                            } else {
                                PALE
                            },
                            LIGHT,
                            5,
                        );
                    }
                }
            }
        }
    }
    if let Some(f) = fx {
        let u = (f.age / 0.88).min(1.);
        let q = f.p.lerp(f.to, u) + Y * (0.11 + (u * std::f32::consts::PI).sin() * 1.50);
        let forward = (c.eye - q).with_y(0.).normalize_or(Z);
        let angle = forward.x.atan2(forward.z);
        if let Some(b) = f.bow {
            let tip = a.rod(b, c, -0.84 * u);
            a.line(tip, q, 0.011, PALE);
        }
        for j in 0..f.n {
            let side = if j == 0 { 1. } else { -1. };
            let twist = ((u * 21. + j as f32 * 0.87).sin()) * side;
            let r = 1.56 - u * u * 0.57;
            let body = q
                + forward.cross(Y) * (0.26 * side * (f.n - 1) as f32)
                + Y * (0.21 * side * (f.n - 1) as f32);
            a.fish(body, f.kind, r, angle + side * 1.13, twist, false);
        }
        for i in 0..12 {
            let x = i as f32;
            let v = f.p + radial(x / 12.) * u * 1.27;
            let y = 0.084 + u * (1. - u) * (2.8 + 2.64 * (x * 1.62).cos());
            a.round(v + Y * y, vec3(0.023, 0.061, 0.023), PALE, LIGHT);
        }
    }
}
