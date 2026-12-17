//! Split-plank hulls, sail cloth, lashings, helmsman and crest strips.
//! Model space is +Z forward, +X port. Keeping the frame right handed
//! lets the same lathe generate masts, line work and thwarts under heel.
use super::*;
mod crew;
mod rigging;

const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const O: Vec3 = Vec3::ZERO;
const TIMBER: f32 = 34.;
const TWINE: f32 = 35.;
const FABRIC: f32 = 20.25;
const METAL: f32 = 106.;
const MATTE: f32 = 105.;
const EMBER: f32 = 109.;
const BRASS: Vec3 = vec3(0.89, 0.482, 0.128);
const IRON: Vec3 = vec3(0.045, 0.062, 0.068);
const HONEY: Vec3 = vec3(0.58, 0.28, 0.09);
const OAK: Vec3 = vec3(0.30, 0.106, 0.029);
const TAR: Vec3 = vec3(0.081, 0.028, 0.011);
const COIR: Vec3 = vec3(0.56, 0.34, 0.13);
const LINEN: Vec3 = vec3(0.945, 0.802, 0.56);
const INK: Vec3 = vec3(0.027, 0.092, 0.124);
const SCARLET: Vec3 = vec3(0.79, 0.068, 0.028);

fn paint_colors(k: usize) -> (Vec3, Vec3) {
    match k {
        261 => (SCARLET, HONEY),
        262 => (vec3(0.028, 0.32, 0.34), LINEN),
        263 => (vec3(0.016, 0.29, 0.43), vec3(0.97, 0.52, 0.046)),
        264 => (vec3(0.405, 0.069, 0.036), vec3(0.98, 0.70, 0.26)),
        _ => (vec3(0.025, 0.115, 0.25), vec3(0.81, 0.083, 0.022)),
    }
}

struct Yard<'a> {
    m: &'a mut Mesh,
    origin: Vec3,
    port: Vec3,
    up: Vec3,
    fore: Vec3,
    near: bool,
    primary: Vec3,
    trim: Vec3,
}
impl Yard<'_> {
    fn axis(&self, p: Vec3) -> Vec3 {
        self.port * p.x + self.up * p.y + self.fore * p.z
    }
    fn point(&self, p: Vec3) -> Vec3 {
        self.origin + self.axis(p)
    }
    fn vertex(&mut self, p: Vec3, n: Vec3, col: Vec3, mat: f32, uv: Vec2) -> u32 {
        if matches!(mat, TIMBER | TWINE) {
            let v = self.m.v(self.point(p), self.axis(n), col, 4.25, 0.975);
            self.m.motion([mat, 64. + uv.x, uv.y, 0.]);
            v
        } else {
            self.m.v(self.point(p), self.axis(n), col, mat, 0.975)
        }
    }
    fn quad(&mut self, points: [Vec3; 4], col: Vec3, mat: f32) {
        let [a, b, c, d] = points;
        let n = (c - a).cross(d - b).normalize_or_zero();
        if n == O {
            return;
        }
        let u = (b - a).normalize_or_zero();
        let v = n.cross(u);
        let j = self.m.vtx.len() as u32;
        for p in points {
            self.vertex(p, n, col, mat, vec2((p - a).dot(u), (p - a).dot(v)));
        }
        if a != b && b != c {
            self.m.tri(j, j + 1, j + 2)
        }
        if a != d && c != d {
            self.m.tri(j, j + 2, j + 3)
        }
    }
    fn fabric(&mut self, [a, b, c, d]: [Vec3; 4], col: Vec3) {
        self.quad([a, b, c, d], col, FABRIC);
        self.quad([d, c, b, a], col, FABRIC)
    }
    // Keep the grain attached to the boat across the full length of a
    // strake. UVs based on each face's edge repeat every few centimetres.
    fn plank(&mut self, points: [Vec3; 4], band: Option<usize>, col: Vec3) {
        let [a, b, c, d] = points;
        let n = (c - a).cross(d - b).normalize_or_zero();
        let k = self.m.vtx.len() as u32;
        for (i, p) in points.into_iter().enumerate() {
            let uv = if let Some(j) = band {
                vec2(
                    p.z * 0.82,
                    (j as f32 + if i < 2 { 0.07 } else { 0.93 }) * 0.16,
                )
            } else {
                vec2(p.z, p.x * 1.18)
            };
            self.vertex(p, n, col, TIMBER, uv);
        }
        self.m.quad(k, k + 1, k + 2, k + 3);
    }
    fn cuboid(&mut self, p: Vec3, x: Vec3, y: Vec3, z: Vec3, col: Vec3, mat: f32) {
        for (a, b, c) in [(x, y, z), (z, x, y), (y, z, x)] {
            for sign in [-1., 1.] {
                let h = p + c * sign;
                let w = a * sign;
                self.quad(
                    [h - w - b, h + w - b, h + w + b, h - w + b],
                    col * (0.87 + 0.13 * c.normalize_or_zero().y * sign),
                    mat,
                )
            }
        }
    }
    fn block(&mut self, p: Vec3, d: Vec3, col: Vec3, mat: f32) {
        self.cuboid(
            p,
            X * (d.x * 0.5),
            Y * (d.y * 0.5),
            Z * (d.z * 0.5),
            col,
            mat,
        )
    }
    fn frame(axis: Vec3) -> (Vec3, Vec3) {
        let base = if axis.y.abs() > 0.98 { Z } else { Y };
        let x = base.cross(axis).normalize_or_zero();
        (x, axis.cross(x))
    }
    fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, col: Vec3) {
        let (x, y) = Self::frame((b - a).normalize_or_zero());
        self.cuboid(
            (a + b) * 0.5,
            x * w * 0.5,
            y * h * 0.5,
            (b - a) * 0.5,
            col,
            TIMBER,
        )
    }
    fn tube(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, col: Vec3, mat: f32, sides: usize) {
        let length = (b - a).length();
        if length < 0.0001 {
            return;
        }
        let axis = (b - a) / length;
        let (x, y) = Self::frame(axis);
        let start = self.m.vtx.len() as u32;
        let slope = (r0 - r1) / length;
        let count = if self.near { sides } else { sides.min(5) };
        for j in 0..=count {
            let angle = TAU * j as f32 / count as f32;
            let (s, c) = angle.sin_cos();
            let w = x * c + y * s;
            let norm = (w + axis * slope).normalize();
            let i = self.vertex(a + w * r0, norm, col, mat, vec2(0., angle * r0));
            self.vertex(b + w * r1, norm, col, mat, vec2(length, angle * r1));
            if j > 0 {
                self.m.quad(i - 2, i, i + 1, i - 1)
            }
        }
        if r0.max(r1) > 0.028 {
            for j in 1..(count - 1) as u32 {
                self.m.tri(start, start + j * 2 + 2, start + j * 2);
                self.m.tri(start + 1, start + j * 2 + 1, start + j * 2 + 3);
            }
        }
    }
    fn rope(&mut self, a: Vec3, b: Vec3, r: f32) {
        self.tube(a, b, r, r, COIR, TWINE, 5)
    }
    fn post(&mut self, a: Vec3, b: Vec3, r: f32, col: Vec3) {
        self.tube(a, b, r, r, col, TIMBER, 9)
    }
    fn ball(&mut self, p: Vec3, r: Vec3, col: Vec3, mat: f32) {
        let n = if self.near { 10 } else { 6 };
        let south = self.vertex(p - r * Y, -Y, col, mat, Vec2::ZERO);
        let north = self.vertex(p + r * Y, Y, col, mat, Vec2::ONE);
        let mut old = 0;
        for j in 1..6 {
            let (h, w) = ((j as f32 / 6. - 0.5) * PI).sin_cos();
            let start = self.m.vtx.len() as u32;
            for i in 0..=n {
                let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
                let unit = vec3(s * w, h, c * w);
                let k = self.vertex(
                    p + r * unit,
                    (unit / r).normalize(),
                    col,
                    mat,
                    vec2(i as f32, j as f32),
                );
                if i > 0 {
                    if j == 1 {
                        self.m.tri(south, k, k - 1)
                    } else {
                        self.m.quad(old + i - 1, old + i, k, k - 1)
                    }
                    if j == 5 {
                        self.m.tri(k - 1, k, north)
                    }
                }
            }
            old = start
        }
    }

    fn hull(&mut self, b: Boat) {
        let r = rig(b.k);
        let h = r.length * 0.5;
        let radius = r.beam * 0.5;
        let deck = board_height(b.k);
        let bands = [-0.26, 0., 0.15, 0.33, 0.51, 0.70, 0.79, 0.95, 1.];
        let colors = [
            TAR,
            IRON,
            OAK * 0.8,
            OAK,
            self.primary,
            self.trim,
            self.primary,
            BRASS,
        ];
        let ns = if self.near { 24 } else { 12 };
        let path = |u: f32, f: f32| {
            let flare = (0.58 + 0.42 * (f.clamp(0., 1.) * PI * 0.55).sin()).max(0.12);
            let broad = shape(b.k, u) * radius;
            let keel = (-r.light - 0.12) * (1. - 0.60 * u.powi(4));
            let sheer = deck + 0.23 + u.powi(4) * if u > 0. { 0.45 } else { 0.20 };
            let rise = if f < 0. {
                keel - 0.075
            } else {
                keel + (sheer - keel) * f
            };
            let w = if f < 0. { 0.04 } else { broad * flare };
            vec3(w, rise, u * h * (0.94 + 0.06 * f))
        };
        for i in 0..ns {
            let u = 2. * i as f32 / ns as f32 - 1.;
            let v = 2. * (i + 1) as f32 / ns as f32 - 1.;
            let left = path(u, 1.);
            let right = path(v, 1.);
            let across = vec3(-1., 1., 1.);
            let board = |u| vec3(shape(b.k, u) * radius * 0.966, deck, u * h * 0.981);
            let a = board(u);
            let d = board(v);
            // A diver can inspect the underside. Close the keel between
            // the two garboards instead of leaving a slit under the deck.
            let ka = path(u, bands[0]);
            let kb = path(v, bands[0]);
            self.quad([ka, kb, kb * across, ka * across], TAR, TIMBER);
            self.plank([a, a * across, d * across, d], None, HONEY * 0.70);
            for sign in [-1., 1.] {
                let mirror = vec3(sign, 1., 1.);
                for (j, &color) in colors.iter().enumerate() {
                    let f = bands[j];
                    let g = bands[j + 1];
                    let x = path(u, f) * mirror;
                    let y = path(v, f) * mirror;
                    let z = path(v, g) * mirror;
                    let w = path(u, g) * mirror;
                    let panel = if sign > 0. {
                        [y, x, w, z]
                    } else {
                        [x, y, z, w]
                    };
                    if j == 7 {
                        self.quad(panel, color, METAL)
                    } else {
                        self.plank(panel, Some(j), color)
                    }
                }
                let start = left * mirror;
                let end = right * mirror;
                let ia = start - X * sign * 0.045;
                let ib = end - X * sign * 0.045;
                self.quad(
                    if sign > 0. {
                        [a * mirror, d * mirror, ib, ia]
                    } else {
                        [d * mirror, a * mirror, ia, ib]
                    },
                    OAK,
                    TIMBER,
                );
                self.beam(start, end, 0.095, 0.064, HONEY);
                if self.near && i % 3 == 1 {
                    self.post(a * mirror - X * sign * 0.05, ia, 0.036, TAR);
                    self.ball(ia + Y * 0.037, Vec3::splat(0.029), BRASS, METAL);
                }
            }
        }
        let mirror = vec3(-1., 1., 1.);
        for u in [-1., 1.] {
            let top = path(u, 1.);
            for j in 0..bands.len() - 1 {
                let a = path(u, bands[j]);
                let b = path(u, bands[j + 1]);
                self.quad(
                    if u > 0. {
                        [a * mirror, a, b, b * mirror]
                    } else {
                        [a, a * mirror, b * mirror, b]
                    },
                    self.primary,
                    TIMBER,
                );
            }
            self.beam(top, top * mirror, 0.09, 0.10, HONEY);
            self.post(
                vec3(0., deck - 0.32, u * h * 0.94),
                vec3(0., top.y + 0.15, u * h * 1.017),
                0.068,
                TAR,
            );
            self.tube(
                vec3(0., top.y, u * h * 1.005),
                vec3(0., top.y + 0.16, u * h * 1.02),
                0.076,
                0.09,
                BRASS,
                METAL,
                8,
            );
        }
        for u in [-0.56, 0.55] {
            self.block(
                vec3(0., deck + 0.15, u * h),
                vec3(shape(b.k, u) * r.beam * 0.94, 0.089, 0.31),
                HONEY,
                TIMBER,
            )
        }
        let blade = vec3(0., 0.45, -h - 0.17);
        self.post(blade - Y * 0.83, blade + Y * 0.33, 0.064, TAR);
        let (sine, cosine) = (b.rudder * 0.54).sin_cos();
        let tiller = vec3(sine, 0., cosine);
        self.cuboid(
            blade - Y * 0.50 - tiller * 0.13,
            Y.cross(tiller) * 0.049,
            Y * 0.38,
            tiller * 0.183,
            OAK,
            TIMBER,
        );
        for lift in [-0.13, 0.21] {
            let joint = blade + Y * lift;
            self.beam(joint, joint + Z * 0.24, 0.083, 0.058, TAR);
            self.tube(
                joint - Y * 0.036,
                joint + Y * 0.036,
                0.082,
                0.082,
                BRASS,
                METAL,
                8,
            );
        }
        self.post(
            blade + Y * 0.31,
            vec3(0.10 + b.rudder * 0.39, deck + 0.67, -0.55 * h),
            0.044,
            HONEY,
        );
    }
}
fn shape(k: usize, u: f32) -> f32 {
    let stern = if u < 0. {
        match k {
            261 => 0.065,
            262 => 0.75,
            263 => 0.46,
            264 => 0.71,
            _ => 0.38,
        }
    } else if k == 262 {
        0.36
    } else {
        0.045
    };
    1. - (1. - stern) * u.abs().powf(if k == 261 { 2.24 } else { 2.82 })
}
fn board_height(k: usize) -> f32 {
    match k {
        261 => 0.22,
        262 => 0.28,
        263 => 0.38,
        264 => 0.58,
        _ => 0.49,
    }
}

pub(super) fn paint(b: Boat, m: &mut Mesh, c: Camera, aboard: bool) {
    let center = pose(b, c);
    let f = b.forward();
    let port = Y.cross(f);
    let r = rig(b.k);
    let tip = f * (r.length * 0.37);
    let lateral = port * (r.beam * 0.56);
    let pitch =
        ((level(b.p + tip, c) - level(b.p - tip, c)) / (tip.length() * 2.)).clamp(-0.19, 0.19);
    let heel = ((level(b.p + lateral, c) - level(b.p - lateral, c)) / (lateral.length() * 2.)
        * 0.56
        + 0.036 * wind(c).dot(port) * c.sky.wind
        - 0.10 * b.rudder * (b.speed / r.cruise))
        .clamp(-0.22, 0.22);
    let forward = (f + Y * pitch).normalize();
    let up = forward.cross(port + Y * heel).normalize();
    let (primary, trim) = paint_colors(b.k);
    let mut yard = Yard {
        m,
        origin: center,
        fore: forward,
        port: up.cross(forward),
        up,
        near: center.distance(c.eye) < 33.,
        primary,
        trim,
    };
    yard.hull(b);
    yard.outfit(b, c, aboard);
    if aboard {
        yard.skipper(b)
    }
    yard.water(b, c);
}
