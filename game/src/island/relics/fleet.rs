//! Alternative rigs and paint for the recovered Cove models. The original
//! templates remain shared. No geometry is copied until a site is streamed.
use super::*;

pub(super) struct Vessel {
    id: usize,
    index: usize,
    dimensions: Vec3,
    primary: Vec3,
    trim: Vec3,
    attitude: Quat,
    pivot: Vec3,
}
fn dye(rgb: u32) -> Vec3 {
    vec3(
        (rgb >> 16) as f32,
        ((rgb >> 8) & 255) as f32,
        (rgb & 255) as f32,
    ) / 255.
}
// The tug and galley settle against sampled, uneven bottom profiles. Register
// fittings against the top of each mast in the recovered mesh once, instead
// of duplicating the legacy terrain sampler here.
fn mast_offset(id: usize, orientation: Quat, at: Vec3) -> f32 {
    use std::sync::OnceLock;
    static TUG: OnceLock<f32> = OnceLock::new();
    static GALLEY: OnceLock<f32> = OnceLock::new();
    let cache = if id == 2 { &TUG } else { &GALLEY };
    *cache.get_or_init(|| {
        let target = orientation * at;
        let top = recovery::model(id, false)
            .vertices
            .iter()
            .filter_map(|v| {
                let p = Vec3::from(v.pos) - target;
                (p.x * p.x + p.z * p.z < 0.27 * 0.27).then_some(p.y)
            })
            .max_by(f32::total_cmp);
        top.unwrap_or_default()
    })
}

const TUG_PEAK: Vec3 = Vec3::new(5.124, 6.080, -0.736);
const GALLEY_FRACTURE: Vec3 = Vec3::new(-1.05, 4.60, 0.29);
impl Vessel {
    pub(super) fn new(id: usize, index: usize) -> Self {
        let (primary, trim) = if id == 4 {
            [
                (0xf14726, 0xffdd8e),
                (0x00afb0, 0xf4f3db),
                (0xffae1a, 0x314059),
                (0x424dbc, 0xffcc46),
                (0xeaf7fa, 0xfa6927),
            ]
        } else {
            [
                (0xd54a39, 0xfcd895),
                (0x214fa2, 0xf1c06a),
                (0x088f74, 0xb4f5d8),
                (0xe39325, 0x233f6f),
                (0x933f8d, 0xf1bad0),
            ]
        }[index];
        // At rest all fittings, corrosion and growth share the same affine
        // deformation. Each axis fits inside the surveyed collision envelope.
        let dimensions = [
            vec3(1., 0.88, 0.98),
            vec3(0.91, 1., 0.93),
            vec3(1., 0.985, 0.85),
            vec3(0.96, 0.78, 1.),
            vec3(0.86, 0.965, 1.),
        ][index];
        let (attitude, y) = match id {
            0 => (
                Quat::from_rotation_y(0.19)
                    * Quat::from_rotation_z(-0.115)
                    * Quat::from_rotation_x(0.255),
                4.93 - 2.45 + crate::scene::env::wreck::berth(crate::scene::Reef::Moonveil, 0)[1],
            ),
            1 => (
                Quat::from_rotation_y(-0.197) * Quat::from_rotation_x(0.079),
                4.4 - 4.484,
            ),
            2 => {
                let q = Quat::from_rotation_y(0.123)
                    * Quat::from_rotation_z(0.032)
                    * Quat::from_rotation_x(0.218);
                (q, mast_offset(id, q, TUG_PEAK))
            }
            3 => (
                Quat::from_rotation_y(-0.569)
                    * Quat::from_rotation_z(-0.033)
                    * Quat::from_rotation_x(0.129),
                5.68 - 5.821,
            ),
            // The Albatross rests in the flat -5.55 m cut in atoll::height.
            4 => (
                Quat::from_rotation_y(-0.762)
                    * Quat::from_rotation_z(-0.046)
                    * Quat::from_rotation_x(0.159),
                5.44 - 5.55 - 0.123,
            ),
            6 => {
                let q = Quat::from_rotation_y(-0.245)
                    * Quat::from_rotation_z(0.038)
                    * Quat::from_rotation_x(0.51);
                (q, mast_offset(id, q, GALLEY_FRACTURE))
            }
            _ => (Quat::IDENTITY, 0.),
        };
        Self {
            id,
            index,
            dimensions,
            primary: dye(primary),
            trim: dye(trim),
            attitude,
            pivot: Vec3::Y * y,
        }
    }
    /// Rest lengths run along the timber even when the wreck settles onto a
    /// slope or tips to one side. Positive payloads are distinct from the
    /// sail's negative flexion weight. Only solid wood and rope use this.
    pub(super) fn fibre(&self, p: Vec3, normal: Vec3, style: f32) -> [f32; 4] {
        let q = self.attitude.conjugate() * (p - self.pivot);
        let n = self.attitude.conjugate() * normal;
        let mut spine = q.x;
        let mut across = q.y;
        let mut section = q.z;
        if q.y > 1. && q.z.abs() < 0.23 && n.y.abs() < 0.47 {
            // Exposed uprights and mast fragments.
            spine = q.y;
            across = q.x;
        } else if n.y.abs() > 0.72 {
            across = q.z;
            section = q.y;
        } else if self.id == 0 && q.y < 1.54 && q.z.abs() > 0.18 {
            // Follow the same sheer as the fifteen original strakes.
            let fore = (q.x / 5.78).max(0.);
            let aft = (-q.x / 5.26).max(0.);
            let top = 0.56 + 0.76 * fore.powi(3) + 0.49 * aft.powi(3);
            let bottom = -1.61 + 1.30 * fore.powi(5) + 0.78 * aft.powi(4);
            across = (q.y - bottom) / (top - bottom).max(0.45) * 2.4;
        }
        [style, 64. + spine, across, section]
    }
    pub(super) fn fit(&self, p: Vec3) -> Vec3 {
        p * self.dimensions
    }
    pub(super) fn normal(&self, n: Vec3) -> Vec3 {
        n / self.dimensions
    }

    pub(super) fn paint(&self, p: Vec3, style: i32, c: Vec3) -> Vec3 {
        let l = c.max_element();
        // Keep the original salt, worn rivets, glass, rope, brass, lamps,
        // encrusting organisms and the dark undersides of recesses.
        if l < 0.25 {
            return c;
        }
        let (t, amount) = match (self.id, style) {
            (0, 26) => {
                let q = self.attitude.conjugate() * (p - self.pivot);
                let x = q.x + 1.66;
                let y = q.y - 3.48 + 0.25 * x;
                let mark = match self.index {
                    0 => (x + 0.36 * y).abs() % 1.46 < 0.35,
                    1 => (x * x + y * y) < 0.58 || y.abs() > 1.05,
                    2 => (y + 0.47 * x.abs() - 0.55).abs() < 0.21,
                    3 => (x.abs() * 1.21 + y.abs()) % 2.13 < 0.54,
                    _ => (0.59 * x * x + y * y - 0.72).abs() < 0.28 || x.abs() > 2.26,
                };
                (if mark { self.trim } else { self.primary }, 0.90)
            }
            (0 | 6, 21) if p.y > 0.72 => {
                let band = p.y + 0.105 * p.x;
                (
                    if (band - 1.53).abs() < 0.12 {
                        self.trim
                    } else {
                        self.primary
                    },
                    if band < 1.08 { 0.28 } else { 0.71 },
                )
            }
            (1, 26) => (if c.z > c.x { self.primary } else { self.trim }, 0.82),
            (1, 21) if p.y > 0.87 => (self.primary, 0.46),
            (2, 28) if c.x > c.y * 1.4 || c.y > c.x * 1.45 || l > 0.62 => {
                (if l > 0.62 { self.trim } else { self.primary }, 0.82)
            }
            (3 | 4, 18) => {
                let red = c.x - c.z;
                if red > 0.14 {
                    (
                        if c.y > c.x * 0.60 {
                            self.trim
                        } else {
                            self.primary
                        },
                        0.96,
                    )
                } else if l > 0.43 {
                    let q = self.attitude.conjugate() * (p - self.pivot);
                    let edge = if self.id == 4 {
                        q.z.abs() > 3.5 || q.x < -4.42
                    } else {
                        q.y > 1.58
                    };
                    (self.primary, if edge { 0.70 } else { 0.39 })
                } else {
                    return c;
                }
            }
            _ => return c,
        };
        let wear = (0.22 + 0.99 * l).min(1.06);
        c.lerp(t * wear, amount).min(Vec3::ONE)
    }
    pub(super) fn fittings(&self, m: &mut Mesh, anchor: Vec3, orientation: Quat, size: f32) {
        let mut rig = Outfit {
            m,
            vessel: self,
            anchor,
            orientation,
            size,
        };
        match self.id {
            0 => rig.packet(),
            1 => rig.signal(vec3(0., 1.701, -0.614), vec3(0.328, 7.581, -1.002), 1.0),
            2 => rig.signal(TUG_PEAK - vec3(0.398, 0.547, -0.115), TUG_PEAK, 0.78),
            3 => rig.sampler(),
            4 => rig.flying_boat(),
            6 => rig.signal(vec3(-1.55, 0.1, 0.), vec3(-1.1, 4.12, 0.26), 0.91),
            _ => {}
        }
    }
}

use std::f32::consts::{PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

struct Outfit<'a> {
    m: &'a mut Mesh,
    vessel: &'a Vessel,
    anchor: Vec3,
    orientation: Quat,
    size: f32,
}
impl Outfit<'_> {
    // Build in the authored frame, so the same list and pitch apply to
    // sockets, supports and fabric as to their parent hull. Evaluate tangents
    // locally to avoid loss of precision at the edge of a kilometre tile.
    fn surface(
        &mut self,
        nu: u32,
        nv: u32,
        style: f32,
        shape: impl Fn(f32, f32) -> Vec3,
        ink: impl Fn(f32, f32) -> Vec3,
    ) {
        let ship = self.vessel;
        let row = nu + 1;
        for j in 0..=nv {
            let v = j as f32 / nv as f32;
            for i in 0..=nu {
                let u = i as f32 / nu as f32;
                let a = shape(u, v);
                let du = shape(u + 0.001, v) - shape(u - 0.001, v);
                let dv = shape(u, v + 0.001) - shape(u, v - 0.001);
                let n =
                    (self.orientation * ship.normal(ship.attitude * du.cross(dv))).normalize_or(Y);
                let p = self.anchor
                    + self.orientation * (ship.fit(ship.pivot + ship.attitude * a) * self.size);
                let shade = 0.90
                    + 0.053 * (a.x * 9.51 - a.y * 6.53 + a.z * 3.42).sin()
                    + 0.032 * (a.z * 23.1 - a.x * 17.41).cos();
                let k = self.m.v(p, n, ink(u, v) * shade, 4.25, 0.96);
                // Normalized anchoring for foresails and free-flying pennants.
                let fill = if style == 26. && nu == 42 && nv == 25 {
                    (PI * v).sin().max(0.) * u.sqrt()
                } else if style == 26. && nu == 31 && nv == 12 {
                    u.sqrt() * (0.84 + 0.16 * (v * PI).sin())
                } else {
                    0.
                };
                self.m.motion([style, -fill, 0., 0.]);
                if i > 0 && j > 0 {
                    self.m.quad(k - row - 1, k - row, k, k - 1);
                }
            }
        }
    }
    fn rod(&mut self, a: Vec3, b: Vec3, r: f32, c: Vec3, material: f32) {
        let (e, f) = (b - a).normalize().any_orthonormal_pair();
        self.surface(
            if r > 0.05 { 12 } else { 7 },
            1,
            material,
            |u, v| {
                let (sn, cs) = (u * TAU).sin_cos();
                a.lerp(b, v) + (e * cs + f * sn) * r
            },
            |_, _| c,
        );
    }
    fn blister(&mut self, p: Vec3, r: Vec3, c: Vec3, band: Vec3, mat: f32) {
        self.surface(
            24,
            24,
            mat,
            |u, v| {
                let (s, t) = (u * TAU).sin_cos();
                let (x, w) = ((v - 0.5) * 3.139).sin_cos();
                p + r * vec3(x, t * w, s * w)
            },
            |_, v| {
                if (v - 0.67).abs() < 0.059 || v < 0.21 {
                    band
                } else {
                    c
                }
            },
        );
    }
    fn foil(&mut self, base: Vec3, span: Vec3, axis: Vec3, chord: f32, sweep: f32) {
        let (primary, trim) = (self.vessel.primary, self.vessel.trim);
        // An elliptical leading edge, pinched at the trailing edge. The
        // painted root fairing and tip are bands of the actual airfoil.
        self.surface(
            28,
            23,
            18.,
            |u, v| {
                let (s, c) = (u * TAU).sin_cos();
                let taper = 1. - 0.30 * v - 0.23 * v.powi(8) - 0.465 * v.powi(38);
                base + span * v - X * (sweep * v + 0.08 * v.powi(6))
                    + (X * c + axis * s * (0.118 + 0.063 * c)) * taper * chord * 0.5
            },
            |_, v| {
                if !(0.10..0.81).contains(&v) || (v - 0.64).abs() < 0.035 {
                    trim
                } else {
                    primary
                }
            },
        );
    }
    fn flying_boat(&mut self) {
        let (primary, trim) = (self.vessel.primary, self.vessel.trim);
        let iron = dye(0x4b555b);
        let brass = dye(0xba8e57);
        match self.vessel.index {
            0 => {
                for s in [-1., 1.] {
                    let root = vec3(-6.75, 2.70, 2.23 * s);
                    self.foil(root, Y * 1.66 + Z * (s * 0.17), -Z, 1.42, 0.33);
                    self.rod(
                        vec3(-6.61, 2.71, 1.58 * s),
                        root + Y * 0.69,
                        0.026,
                        iron,
                        28.,
                    );
                    self.blister(root + 0.07 * Y, vec3(0.76, 0.13, 0.16), trim, primary, 18.);
                }
            }
            1 => {
                // Twin streamlined supports on the inboard wing carry a
                // shallow survey dome with a dark rubber seam.
                for s in [-1., 1.] {
                    let a = vec3(0.43, 3., s * 0.81);
                    self.rod(a, a + vec3(-0.22, 1.17, -s * 0.36), 0.106, primary, 18.);
                    self.rod(
                        a + X * 0.81,
                        a + vec3(-0.22, 1.17, -s * 0.36),
                        0.046,
                        iron,
                        28.,
                    );
                }
                let center = vec3(0.25, 4.17, 0.);
                self.blister(center, vec3(1.65, 0.29, 1.53), trim, primary, 18.);
                self.blister(center, vec3(1.675, 0.108, 1.565), iron, iron, 28.);
            }
            2 => {
                // High auxiliary stabilizer on the central fin.
                let p = vec3(-7.18, 4.73, 0.);
                for s in [-1., 1.] {
                    self.foil(p, Z * (s * 1.79) + Y * 0.13, s * Y, 1.54, 0.18);
                    self.rod(vec3(-7., 4.12, 0.), p + s * Z * 0.91, 0.023, iron, 28.);
                }
                self.blister(p, vec3(0.86, 0.17, 0.21), trim, primary, 18.);
            }
            3 => {
                // Open loop antenna and weather instruments above the cabin.
                let p = vec3(2.67, 3.84, 0.);
                self.blister(p - Y * 0.77, vec3(0.73, 0.185, 0.47), primary, trim, 18.);
                self.rod(p - Y * 0.73, p - Y * 0.43, 0.15, iron, 28.);
                for s in [-1., 1.] {
                    self.surface(
                        36,
                        8,
                        20.,
                        |u, v| {
                            let (su, cu) = (u * TAU).sin_cos();
                            let (sv, cv) = (v * TAU).sin_cos();
                            p + (X * cu + Y * su) * (0.51 + 0.043 * cv)
                                + Z * (0.113 * s + 0.043 * sv)
                        },
                        |u, _| if u < 0.09 || u > 0.89 { trim } else { brass },
                    );
                    self.rod(
                        p - Y * 0.61,
                        p + X * (s * 0.43) - Y * 0.26,
                        0.042,
                        trim,
                        18.,
                    );
                }
            }
            _ => {
                for s in [-1., 1.] {
                    let p = vec3(0.47, 2.45, 3.61 * s);
                    for x in [-0.41, 0.41] {
                        self.rod(p + X * x, p + X * x + Y * 0.61, 0.079, iron, 28.);
                    }
                    self.blister(p, vec3(1.45, 0.34, 0.33), trim, primary, 18.);
                    self.blister(p + X * 1.27, vec3(0.22, 0.16, 0.17), iron, brass, 19.);
                }
            }
        }
    }

    fn mast(&mut self, a: Vec3, b: Vec3) {
        let axis = b - a;
        self.rod(a, b, 0.082, dye(0x674337), 21.);
        for t in [0.08, 0.69, 0.73, 0.96] {
            let p = a + axis * t;
            self.rod(p, p + axis * 0.024, 0.098, dye(0xb89566), 20.);
            // Raised seizings with a salt-darkened groove under each turn.
            for offset in [0.001, 0.009, 0.017] {
                let turn = p + axis * offset;
                self.rod(turn, turn + axis * 0.005, 0.105, dye(0x725039), 21.);
            }
        }
        self.blister(b, Vec3::splat(0.102), self.vessel.trim, dye(0x9e693d), 20.);
    }
    fn pennant(&mut self, point: Vec3, length: f32, drop: f32) {
        let (primary, trim) = (self.vessel.primary, self.vessel.trim);
        self.surface(
            31,
            12,
            26.,
            |u, v| {
                let t = u * (1. - 0.31 * (1. - (v * 2. - 1.).abs()) + 0.026 * (v * 27.).sin());
                point
                    + vec3(
                        length * t,
                        -drop * v + t * (0.17 * (t * 8.).sin() - 0.16),
                        0.22 * (t * 7.).sin() + 0.08 * t * (15. * t + v * 2.).sin(),
                    )
            },
            |u, v| {
                if !(0.12..0.88).contains(&v) || (u - 0.36).abs() < 0.095 {
                    trim
                } else {
                    primary
                }
            },
        );
    }
    fn basket(&mut self, mast: Vec3, axis: Vec3) {
        let (e, f) = axis.any_orthonormal_pair();
        let oak = dye(0x794738);
        let trim = self.vessel.trim;
        let rim = |a: f32| e * a.cos() + f * a.sin();
        for j in 0..20 {
            let a = j as f32 * TAU / 20.;
            let b = a + TAU / 20.;
            self.rod(mast, mast + rim(a) * 0.46, 0.047, oak, 21.);
            self.surface(
                2,
                3,
                21.,
                |u, v| mast + rim(a + (b - a) * u * 0.96) * (0.45 + v * 0.17) + axis * (0.58 * v),
                |_, v| {
                    if v > 0.88 {
                        trim
                    } else {
                        oak * (0.85 + (a * 9.).cos() * 0.18)
                    }
                },
            );
            for v in [0.07, 0.49] {
                let p = |q| mast + rim(q) * (0.46 + v * 0.29) + axis * v;
                self.rod(p(a), p(b), 0.033, dye(0x9f885c), 20.);
            }
        }
    }
    fn foresail(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        let (primary, trim) = (self.vessel.primary, self.vessel.trim);
        let rope = dye(0xc69768);
        self.rod(a, b, 0.019, rope, 25.);
        self.rod(a, c, 0.022, rope, 25.);
        self.rod(c, d, 0.024, rope, 25.);
        let cloth = |u: f32, v: f32| {
            // The head and tack stay fastened. Only the free hem and corner
            // fray, with wider creases higher up under tension.
            let hem =
                v.powi(5) * (u * PI).sin() * (0.061 * (u * 38.).sin() + 0.032 * (u * 114.).cos());
            let free = (v * PI).sin() * (u * PI).sin();
            let fold = 0.056 * (u * 36. + 4. * v).cos() + 0.031 * (u * 71. - 2. * v).sin();
            a.lerp(b, u).lerp(c.lerp(d, u), v + hem)
                + Z * (free * (0.39 + fold) + u * v * fold * 0.46)
        };
        self.surface(42, 25, 26., cloth, |u, v| {
            if !(0.035..0.96).contains(&u) || v < 0.067 || (v + u * 0.39 - 0.55).abs() < 0.073 {
                trim
            } else {
                primary * (0.88 + 0.12 * (u * 43. + 2.2 * v).sin())
            }
        });
    }
    fn packet(&mut self) {
        let rope = dye(0xba996c);
        // These points are fastened to the foremast after the break in
        // wreck::build. Only the bow beyond x=2.17 has the full twist.
        let axis = vec3(2.2, -0.57, 0.);
        let twist = Quat::from_rotation_z(0.102) * Quat::from_rotation_x(-0.49);
        let bow = |p| axis + twist * (p - axis) + vec3(-0.03, -0.06, -0.69);
        let stub = bow(vec3(3.81, 2.83, -0.395));
        let joint = bow(vec3(2.92, 0.49, 0.).lerp(vec3(3.81, 2.83, -0.395), 0.869));
        let heel = bow(vec3(5.63, 1.42, 0.184));
        let mast = |t| vec3(-1.1, 0.37, 0.).lerp(vec3(-2.068, 6.08, -0.58), t);
        let fore = stub
            + [
                vec3(-0.36, 1.98, 0.04),
                vec3(-0.41, 1.72, 0.06),
                Vec3::ZERO,
                vec3(0.56, 1.17, -0.34),
                vec3(-0.62, 2.24, 0.02),
            ][self.vessel.index];
        if self.vessel.index != 2 {
            self.mast(joint, fore);
            self.rod(heel, fore, 0.025, rope, 25.);
            self.rod(fore, mast(0.93), 0.016, rope, 25.);
        }
        match self.vessel.index {
            0 => {
                self.foresail(fore, fore.lerp(heel, 0.064), joint, heel);
                self.pennant(fore - Y * 0.08, -1.45, 0.37);
            }
            1 => {
                let mid = fore.lerp(joint, 0.11);
                let r = vec3(1.63, -0.22, 0.57);
                self.mast(mid - r, mid + r);
                self.foresail(
                    mid - r,
                    mid + r,
                    mid - r * 0.73 - 1.38 * Y + 0.31 * Z,
                    mid + r * 0.79 - Y * 1.11 + Z * 0.44,
                );
                self.rod(heel, mid + r, 0.021, rope, 25.);
            }
            2 => {
                self.basket(mast(0.81), (mast(1.) - mast(0.)).normalize());
                self.pennant(stub, 1.74, 0.49);
                self.pennant(mast(0.926), 2.61, 0.47);
            }
            3 => {
                self.pennant(fore, 2.45, 0.65);
                self.pennant(fore.lerp(joint, 0.46), 1.93, 0.39);
                let (primary, trim) = (self.vessel.primary, self.vessel.trim);
                let mut last = mast(0.93);
                // Spaced lengths of loose signal bunting along the stay.
                for i in 1..=8 {
                    let p = mast(0.93).lerp(fore, i as f32 / 8.);
                    let q = p.lerp(last, 0.57);
                    let end = q.lerp(p, 0.5) - Y * 0.53;
                    self.surface(
                        8,
                        9,
                        26.,
                        |u, v| {
                            q.lerp(p, u).lerp(end, v * 0.98)
                                + Z * (v * 0.14 + 0.041 * (u * 7.).sin() * (v * PI).sin())
                        },
                        |_, _| if i % 2 == 0 { trim } else { primary },
                    );
                    last = p;
                }
            }
            _ => {
                self.basket(mast(0.81), (mast(1.) - mast(0.)).normalize());
                self.foresail(fore, fore.lerp(heel, 0.11), joint, heel);
                let tip = fore.lerp(mast(0.93), 0.58);
                self.foresail(tip, fore, tip.lerp(joint, 0.09), joint);
            }
        }
    }
}

impl Outfit<'_> {
    fn signal(&mut self, foot: Vec3, tip: Vec3, s: f32) {
        // The tug's mast is bent above the yard. Mount its signal at the
        // elbow so the upper end stays below the original height limit.
        let (a, axis) = if self.vessel.id == 2 {
            (foot, vec3(0.68, 3.12, -0.161).normalize())
        } else {
            let axis = (tip - foot).normalize();
            (tip - 0.18 * axis, axis)
        };
        let rope = dye(0xb79468);
        let (primary, trim) = (self.vessel.primary, self.vessel.trim);
        match self.vessel.index {
            0 => self.pennant(a, -2.36 * s, 0.64 * s),
            1 => {
                let yard = vec3(0.9, -0.18, 1.23) * s;
                self.mast(a - yard, a + yard);
                for side in [-1., 1.] {
                    let p = a + yard * side;
                    self.rod(p, a - axis * 0.84, 0.019, rope, 25.);
                    self.pennant(p, -1.59 * s, 0.48 * s);
                }
            }
            2 => {
                // Twin baskets hung on weighted falls.
                let bar = vec3(0.52, -0.14, 0.98) * s;
                self.rod(a - bar, a + bar, 0.052, rope, 21.);
                for side in [-1., 1.] {
                    let p = a + bar * side;
                    let q = p + vec3(-0.34, -1.12 - side * 0.23, side * 0.12) * s;
                    self.rod(p, q, 0.03, rope, 25.);
                    self.blister(q, vec3(0.29, 0.42, 0.29) * s, primary, trim, 26.);
                    self.blister(q, vec3(0.31, 0.115, 0.31) * s, trim, trim, 26.);
                }
            }
            3 => {
                let yard = vec3(1.53, -0.31, 0.85) * s;
                self.mast(a - yard, a + yard);
                // Remnant of a striped awning, still lashed to its yard.
                self.foresail(
                    a - yard,
                    a + yard,
                    a - yard - Y * 1.21 * s - Z * 0.43,
                    a + yard - Y * 0.89 * s - Z * 0.67,
                );
            }
            _ => {
                for i in 0..3 {
                    let j = i as f32;
                    self.pennant(a - axis * (j * 0.39 * s), (-2.62 + j * 0.38) * s, 0.27 * s);
                }
            }
        }
    }
    fn sampler(&mut self) {
        let (primary, trim) = (self.vessel.primary, self.vessel.trim);
        let iron = dye(0x596167);
        for s in [-1., 1.] {
            let side = Z * s;
            let hip = vec3(-1., 2.41, 1.58 * s);
            match self.vessel.index {
                0 => {
                    let base = hip - X * 1.46;
                    self.foil(base, side * 1.47 - Y * 0.17, s * Y, 2.01, 0.27);
                    self.rod(
                        base - Y * 0.57 - side * 0.16,
                        base + side * 1.04,
                        0.048,
                        iron,
                        28.,
                    );
                }
                1 => {
                    for j in [-1., 1.] {
                        let p = hip + X * (0.79 * j) + side * 0.42;
                        self.rod(p - side * 0.51, p, 0.12, iron, 28.);
                    }
                    let p = hip + side * 0.42;
                    self.blister(p, vec3(1.85, 0.37, 0.37), primary, trim, 18.);
                    for d in [-1., 1.] {
                        self.blister(p + X * (0.65 * d), vec3(0.084, 0.36, 0.36), iron, iron, 28.);
                    }
                }
                2 => {
                    let p = hip + X * 2.21;
                    let far = p + vec3(0.29, 0.69, 1.21 * s);
                    self.rod(p - side * 0.17, far, 0.132, primary, 18.);
                    self.rod(p - X * 0.69, far, 0.056, iron, 28.);
                    self.blister(far, vec3(0.57, 0.37, 0.36), primary, trim, 18.);
                    self.blister(
                        far + X * 0.37,
                        vec3(0.26, 0.317, 0.32),
                        dye(0x66a9ae),
                        trim,
                        19.,
                    );
                }
                3 => {
                    let p = hip - X * 2.95 - side * 0.58;
                    self.foil(p, side * 0.67 + Y * 1.39, -Z, 1.72, 0.21);
                    self.foil(p, side * 0.75 - Y * 1.14, Z, 1.52, 0.18);
                }
                _ => {
                    let p = hip + side * 0.46;
                    for h in [-0.31, 0.31] {
                        let a = p + Y * h;
                        self.rod(a - X * 1.26, a + X * 1.26, 0.058, iron, 28.);
                        for x in [-1.17, 1.17] {
                            self.rod(a + X * x, a + X * x - side * 0.54, 0.055, iron, 28.);
                        }
                    }
                    for j in -2..=2 {
                        let q = p + X * (0.511 * j as f32);
                        self.blister(
                            q,
                            vec3(0.218, 0.67, 0.223),
                            if j % 2 == 0 { primary } else { trim },
                            iron,
                            18.,
                        );
                        self.rod(q + Y * 0.61, q + Y * 0.71, 0.086, iron, 28.);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn oak_grain_follows_the_sheer_through_five_rigs() {
        for v in 0..5 {
            let vessel = Vessel::new(0, v);
            for x in [-4.1f32, 0.0, 4.6] {
                let fore = (x / 5.78).max(0.);
                let aft = (-x / 5.26).max(0.);
                let top = 0.56 + 0.76 * fore.powi(3) + 0.49 * aft.powi(3);
                let bottom = -1.61 + 1.30 * fore.powi(5) + 0.78 * aft.powi(4);
                let q = vec3(x, bottom + (top - bottom) * 0.41, 0.73);
                let code = vessel.fibre(
                    vessel.pivot + vessel.attitude * q,
                    vessel.attitude * Vec3::Z,
                    21.,
                );
                assert_eq!(code[0], 21.);
                assert!((code[1] - 64. - x).abs() < 0.00002);
                assert!((code[2] - 2.4 * 0.41).abs() < 0.00002);
            }
        }
    }
    #[test]
    fn every_vessel_has_five_different_solid_rigs_and_finishes() {
        for id in [0, 1, 2, 3, 4, 6] {
            let mut shapes = HashSet::new();
            let mut paint = HashSet::new();
            for index in 0..5 {
                let ship = Vessel::new(id, index);
                let mut rig = Mesh::default();
                ship.fittings(&mut rig, Vec3::ZERO, Quat::IDENTITY, 1.);
                shapes.insert(rig.idx.len());
                paint.insert(ship.primary.to_array().map(f32::to_bits));
                assert!(!rig.idx.is_empty() && rig.idx.len() % 3 == 0);
                assert!(rig.idx.iter().all(|i| (*i as usize) < rig.vtx.len()));
                for point in rig.vtx {
                    assert!(Vec3::from(point.p).is_finite());
                    assert!(Vec3::from(point.n).is_normalized());
                    assert!(Vec3::from(point.col).is_finite());
                    assert_eq!(point.mat, 4.25);
                }
                for neutral in [3, 19, 20, 24, 25, 29] {
                    let c = vec3(0.68, 0.91, 0.42);
                    assert_eq!(ship.paint(vec3(2., 3., 4.), neutral, c), c);
                }
            }
            assert_eq!(shapes.len(), 5, "model {id}");
            assert_eq!(paint.len(), 5, "model {id}");
        }
    }
}
