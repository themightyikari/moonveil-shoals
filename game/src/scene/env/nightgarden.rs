//! Midnight Choir. Violet sea pens carry small curtains of blue lights.
//! Distant white glass sponges and feathered stalks catch the same tide.
use super::*;
use glam::vec3 as v;

type Hue = [f32; 3];
const GLASS: f32 = 12.;
const PEN: f32 = 14.;
const VEIL: f32 = 15.;
const CHAIN: f32 = 16.;
const GOLDEN: f32 = 2.399963;

fn ray(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}
fn sew(m: &mut Mb, k: u32, j: usize, i: usize, width: u32) {
    if j > 0 && i > 0 {
        m.quad(k - width - 1, k - width, k, k - 1);
    }
}

// Compact top-down index of the terrace caps. Sample the actual triangles
// so roots follow any later changes in the rock silhouettes.
struct Caps(HashMap<(i32, i32), Vec<[u32; 3]>>);
impl Caps {
    fn new(m: &Mb) -> Self {
        let mut bins = HashMap::<(i32, i32), Vec<[u32; 3]>>::new();
        for t in m.idx.chunks_exact(3) {
            let first = &m.verts[t[0] as usize];
            if first.col[3] != ROCK || first.pos[2] > -339. {
                continue;
            }
            let a = Vec3::from(first.pos);
            let b = Vec3::from(m.verts[t[1] as usize].pos);
            let c = Vec3::from(m.verts[t[2] as usize].pos);
            let lo = a.min(b).min(c).floor();
            let hi = a.max(b).max(c).floor();
            if hi.x < -22. || lo.x > 24. || hi.z < -432. {
                continue;
            }
            for x in lo.x as i32..=hi.x as i32 {
                for z in lo.z as i32..=hi.z as i32 {
                    bins.entry((x, z)).or_default().push([t[0], t[1], t[2]]);
                }
            }
        }
        Self(bins)
    }
    fn root(&self, m: &Mb, x: f32, z: f32) -> Vec3 {
        let mut y = abyss_height(x, z);
        if let Some(list) = self.0.get(&(x.floor() as i32, z.floor() as i32)) {
            for ids in list {
                let [a, b, c] = ids.map(|i| Vec3::from(m.verts[i as usize].pos));
                let u = b - a;
                let w = c - a;
                let det = u.x * w.z - w.x * u.z;
                if det.abs() < 0.000001 {
                    continue;
                }
                let s = ((x - a.x) * w.z - (z - a.z) * w.x) / det;
                let t = ((z - a.z) * u.x - (x - a.x) * u.z) / det;
                if s >= 0. && t >= 0. && s + t <= 1. {
                    y = y.max(a.y + u.y * s + w.y * t);
                }
            }
        }
        v(x, y, z)
    }
}

fn motion(t: f32, phase: f32, w: f32, edge: f32) -> [f32; 4] {
    [
        (t * t * w).min(0.34),
        phase,
        0.68 + 0.18 * phase.cos(),
        edge,
    ]
}

// Pen leaves grow in opposing ranks. The rachis bends in two axes, and
// the tip rolls back into a curl. The pale distal margins end in a series
// of luminous polyps. Each feather and the spine share one root field.
pub(super) fn quill(m: &mut Mb, p: Vec3, h: f32, a: f32, kind: usize) {
    let shadow = hex(0x160f49);
    let body = hex([0x953f9c, 0x11669c, 0x32249c, 0x981f74][kind % 4]);
    let tip = hex([0xff7fce, 0x74ffe4, 0x8be8ff, 0xd286ff][kind % 4]);
    let dir = ray(a);
    let side = dir.cross(Vec3::Y);
    let roll = 0.58 + 0.33 * (a * 3.).cos();
    let w = h * 0.079;
    let axis = |t: f32| {
        let curl = smoothstep(0.64, 1., t);
        let lift = t - 0.04 - roll * 0.19 * curl * curl;
        let bent = 0.124 * (t * 6.18 + a).sin() * t + t * t * 0.19 + 0.21 * roll * curl;
        p + h * (Vec3::Y * lift + dir * bent + side * 0.083 * t * (a + 6.3 * t).sin())
    };
    let path: [Vec3; 25] = std::array::from_fn(|j| axis(j as f32 / 24.));
    let radii: [f32; 25] = std::array::from_fn(|j| {
        let t = j as f32 / 24.;
        h * (0.019 - 0.013 * t + 0.026 * (1. - smoothstep(0., 0.17, t)))
    });
    tube(
        m,
        &path,
        &radii,
        8,
        &|t| mix3(shadow, body, t.sqrt()),
        PEN,
        &|t| motion(t, a, w, 0.14 * t),
        true,
    );
    for j in 5..24 {
        let t = j as f32 / 24.;
        let root = path[j];
        let tangent = (path[j + 1] - path[j - 1]).normalize();
        let turn = a * 0.38 + t * (1.8 + 1.72 * roll);
        let lateral = ray(turn);
        let n = tangent.cross(lateral).try_normalize().unwrap_or(side);
        let width = n.cross(tangent);
        let wave = (t * PI).sin().sqrt();
        for sign in [-1., 1.] {
            let length =
                h * (0.049 + 0.128 * wave) * (1. + 0.13 * (j as f32 * 2.31 + sign * a).cos());
            let base = root - Vec3::Y * h * 0.003;
            let at = |u: f32| {
                let span = 0.91 * u + 0.073 * (u * 4.).sin();
                let arch = 0.32 * u + 0.33 * u * u;
                base + length
                    * (width * sign * span + tangent * arch + n * 0.14 * u * (5. * u + t).sin())
            };
            for i in 0..7 {
                let u = i as f32 / 6.;
                let q = at(u);
                let trim = (u * PI).sin().max(0.).sqrt();
                let tint = mix3(mix3(shadow, body, u.sqrt()), tip, u.powi(4) * 0.88);
                for (k, s) in [-1_f32, 0., 1.].into_iter().enumerate() {
                    let ridge = 1. - s.abs();
                    let pos =
                        q + h * (tangent * s * (0.004 + 0.013 * trim) + n * ridge * 0.009 * trim);
                    let normal = (n + tangent * s * 0.51).normalize();
                    let glow = 0.11 + 0.49 * u.powi(3) + 0.23 * ridge;
                    let id = m.v(
                        pos,
                        normal,
                        mul3(tint, 0.69 + 0.44 * ridge),
                        PEN,
                        motion(t, a, w, glow),
                    );
                    sew(m, id, i, k, 3);
                }
            }
            for u in [0.66, 0.91] {
                let anchor = at(u);
                let point = anchor + n * h * 0.024 + tangent * h * 0.015;
                tube(
                    m,
                    &[anchor, point],
                    &[h * 0.008, h * 0.006],
                    4,
                    &|s| mix3(body, tip, s),
                    PEN,
                    &|s| motion(t, a, w, 0.42 + 0.58 * s),
                    true,
                );
            }
        }
    }
}

// Venus flower baskets. Bundles of siliceous fibres spiral in opposite
// directions. Their crossing angles change as the walls flare and the
// hollow mouth turns over, leaving real diamond-shaped windows.
fn basket(m: &mut Mb, p: Vec3, h: f32, a: f32) {
    let low = hex(0x163359);
    let teal = mix3(hex(0x28a7ac), hex(0x7056df), 0.5 + 0.46 * a.sin());
    let white = hex(0xd7fff7);
    let tilt = ray(a);
    let axis = |t: f32| p + h * ((t - 0.093) * Vec3::Y + tilt * t * t * 0.32);
    let wall = |t: f32, b: f32| {
        let ridge = 0.043 * (b * 7. + a).sin() + 0.019 * (b * 12. - a).sin();
        let radius = 0.089 + 0.107 * t + 0.047 * (t * 6.31).sin() + t * ridge;
        axis(t) + h * (ray(b) * radius + Vec3::Y * t * ridge)
    };
    for s in [-1., 1.] {
        for i in 0..13 {
            let start = a + i as f32 * TAU / 13.;
            for j in 0..19 {
                let t = j as f32 / 18.;
                let q = t * 0.84 + 0.13;
                let angle = start + s * q * 3.63;
                for (k, f) in [-1., 1.].into_iter().enumerate() {
                    let w = 0.045 + 0.029 * (1. - t);
                    let pos = wall(q, angle + w * f);
                    let color = mix3(low, teal, t.sqrt());
                    let light = mix3(color, white, 0.24 + 0.31 * t + 0.12 * s);
                    let n = (ray(angle) + Vec3::Y * 0.24).normalize();
                    let id = m.v(pos, n, light, GLASS, [0., 0., 0., 0.21 + 0.31 * t]);
                    sew(m, id, j, k, 2);
                }
            }
        }
    }
    for j in 0..=36 {
        let b = TAU * j as f32 / 36.;
        let n = ray(b);
        for (k, (t, r, norm, color, edge)) in [
            (0.89, 0.98, n, teal, 0.26),
            (0.942, 1.12, n, white, 0.67),
            (0.986, 1.08, Vec3::Y, white, 1.),
            (0.99, 0.98, Vec3::Y, teal, 0.46),
            (0.925, 0.89, -n, low, 0.12),
        ]
        .into_iter()
        .enumerate()
        {
            let q = axis(t).lerp(wall(t, b), r);
            let k1 = m.v(q, norm, color, GLASS, [0., 0., 0., edge]);
            sew(m, k1, j, k, 5);
        }
    }
    for j in 0..=24 {
        let b = TAU * j as f32 / 24.;
        for (k, t) in [0., 0.11, 0.18, 0.21].into_iter().enumerate() {
            let q = wall(t, b);
            let id = m.v(q, ray(b), mix3(low, teal, t * 2.7), GLASS, [0., 0., 0., t]);
            sew(m, id, j, k, 4);
        }
    }
}

// Stalked umbrellas. Slender transparent-looking skirts have curled rims,
// radial seams, and a fringe of delicate threads with light-catching tips.
pub(super) fn umbrella(m: &mut Mb, p: Vec3, h: f32, a: f32, close: bool) {
    let base = hex(0x32154c);
    let tint = mix3(hex(0x7f78ed), hex(0x36c6ed), 0.49 + 0.46 * a.sin());
    let rim = mix3(hex(0xece6ff), hex(0xff88cc), 0.41 + 0.31 * a.cos());
    let dir = ray(a);
    let w = h * 0.095;
    let stem = |t: f32| {
        p + h * (Vec3::Y * (t - 0.09) + dir * (0.19 * t + 0.078 * t * (t * 6.4 + a).sin()))
    };
    let path: [Vec3; 9] = std::array::from_fn(|i| stem(i as f32 / 8.));
    let radius = [0.062, 0.053, 0.033, 0.025, 0.021, 0.02, 0.023, 0.039, 0.065].map(|r| h * r);
    tube(
        m,
        &path,
        &radius,
        6,
        &|t| mix3(base, tint, t),
        VEIL,
        &|t| motion(t, a, w, 0.19 * t),
        true,
    );
    let top = stem(1.);
    let shape = |b: f32, u: f32| {
        let groove = (b * 9. + a).cos();
        let ripple = (b * 6. - a).cos() + 0.36 * (b * 15. + a).sin();
        let radius = u * (0.381 + 0.013 * groove + 0.052 * ripple);
        let y = 0.127 - u * u * 0.197 - u.powi(4) * (0.117 + 0.028 * groove) + 0.051 * ripple * u;
        top + h * (ray(b) * radius + Vec3::Y * y)
    };
    let cols = if close { 54 } else { 30 };
    for j in 0..=cols {
        let b = TAU * j as f32 / cols as f32;
        let vein = smoothstep(0.25, 0.95, (b * 9. + a).cos());
        for (k, u) in [0_f32, 0.13, 0.36, 0.58, 0.79, 0.91, 0.97, 1.]
            .into_iter()
            .enumerate()
        {
            let q = shape(b, u);
            let normal = (Vec3::Y + ray(b) * (0.31 * u + 2.36 * u.powi(3))).normalize();
            let shell = mix3(mix3(rim, tint, u.sqrt()), base, 0.52 * u);
            let edge = 0.14 + 0.28 * vein + 0.51 * u.powi(8);
            let color = mix3(shell, rim, (0.27 * vein + 0.71 * u.powi(10)).min(1.));
            let id = m.v(q, normal, color, VEIL, motion(1., a, w, edge));
            sew(m, id, j, k, 8);
        }
    }
    for j in 0..18 {
        let b = TAU * j as f32 / 18.;
        let d = ray(b);
        let cross = d.cross(Vec3::Y);
        let q = shape(b, 1.);
        let len = h * (0.169 + 0.079 * (b * 4. + a).sin());
        for k in 0..6 {
            let t = k as f32 / 5.;
            let mid =
                q + len * (d * t * 0.27 - Vec3::Y * t + cross * 0.28 * t * (t * 5.9 + b).sin());
            let width = h * (0.013 - 0.009 * t + 0.016 * t.powi(9));
            let state = [
                (w + 0.32 * len * t * t).min(0.34),
                a,
                0.68 + 0.18 * a.cos(),
                0.38 + 0.62 * t * t,
            ];
            for (i, sign) in [-1., 1.].into_iter().enumerate() {
                let id = m.v(
                    mid + cross * width * sign,
                    d,
                    mix3(tint, rim, t),
                    VEIL,
                    state,
                );
                sew(m, id, k, i, 2);
            }
        }
    }
}

// The low edge value on the holdfast rises continuously through the
// corkscrew and every bell, giving the shader one uninterrupted signal
// path down the animal without synchronising all the colonies in space.
fn garland(m: &mut Mb, p: Vec3, h: f32, yaw: f32, phase: f32, train: bool) {
    let dark = hex(0x0f417e);
    let blue = hex(0x137fe3);
    let bloom = hex(0xa35bfc);
    let ice = hex(0x4fffea);
    let side = ray(yaw);
    let across = side.cross(Vec3::Y);
    let axis = |t: f32| {
        let b = phase + TAU * (1.14 * t + 0.26 * t * t);
        let reach = (t * 0.135 + 0.061) * (0.62 + 0.37 * (3.1 * t).sin()) * smoothstep(0., 0.32, t);
        let drift = 0.135 * t + 0.064 * t * (b * 0.83).cos();
        let lift = t - 0.039 + 0.016 * t * (b * 2.).sin();
        p + h * (Vec3::Y * lift + side * (reach * b.cos() + drift) + across * reach * b.sin())
    };
    let path: [Vec3; 57] = std::array::from_fn(|i| axis(i as f32 / 56.));
    let r: [f32; 57] = std::array::from_fn(|i| {
        let t = i as f32 / 56.;
        h * (0.0063 + 0.012 * (1. - t).powi(9) - 0.004 * t.powi(5))
    });
    let wave = |t: f32| motion(t, phase, h * 0.064, t);
    tube(
        m,
        &path,
        &r,
        5,
        &|t| mix3(dark, blue, t),
        CHAIN,
        &wave,
        true,
    );
    for i in 0..22 {
        let t = (i as f32 + 3.) / 24.;
        let q = axis(t);
        let b = phase + i as f32 * GOLDEN;
        let out = ray(b);
        let up = (Vec3::Y + out * 0.71).normalize();
        let u = up.any_orthonormal_vector();
        let v = up.cross(u);
        let scale = h * (0.043 + 0.012 * (b * 2.4).cos()) * (0.39 + 0.61 * t);
        let tint = mix3(bloom, ice, (0.5 + 0.46 * b.sin()).powi(2));
        let state = wave(t);
        for j in 0..=8 {
            let a = TAU * j as f32 / 8.;
            let n = u * a.cos() + v * a.sin();
            for (k, (rise, width, color)) in [
                (-0.31, 0.05, dark),
                (-0.26, 0.52, blue),
                (0.03, 0.57, tint),
                (0.61, 0.31, blue),
                (0.78, 0.013, ice),
            ]
            .into_iter()
            .enumerate()
            {
                let pos = q + scale * (n * width + up * rise + out * 0.31);
                let id = m.v(pos, (n + up * rise).normalize(), color, CHAIN, state);
                sew(m, id, j, k, 5);
            }
        }
        for s in 0..2 {
            let base = q + scale * out * 0.34;
            let size = scale * (2.19 + 0.94 * b.cos() + s as f32 * 0.7);
            let lace = ray(b + s as f32 * 1.4);
            for j in 0..9 {
                let f = j as f32 / 8.;
                let z = (f * 6.89 + t * 6. + phase).sin();
                let pos = base + size * f * (out * (0.37 + 0.22 * z) - Vec3::Y + lace * 0.27 * z);
                let width = scale * (0.055 - 0.034 * f + 0.064 * f.powi(12));
                for (k, sign) in [-1., 1.].into_iter().enumerate() {
                    let tint = mix3(dark, tint, 0.18 + 0.81 * f.powi(5));
                    let mut sway = state;
                    sway[0] = (state[0] + 0.18 * size * f * f).min(0.34);
                    let id = m.v(pos + lace * width * sign, out, tint, CHAIN, sway);
                    sew(m, id, j, k, 2);
                }
            }
        }
    }
    // Longer glass threads stream from the crown of older colonies.
    // Start with the same displacement as the central cord, then let
    // each streamer's phase gradually drift into the current.
    if train {
        let anchor = axis(1.);
        let state = wave(1.);
        for i in 0..9 {
            let b = phase + GOLDEN * i as f32;
            let len = h * (0.51 + 0.19 * (b * 3.19).cos());
            let d = ray(b);
            let across = d.cross(Vec3::Y);
            let curl = |t: f32| {
                let width = 0.23 * (1. - (1. - t).powi(5)) + 0.067 * t * (b + t * 6.9).sin();
                let y = 0.094 * (t * 4.).sin() - 0.68 * t * t.sqrt();
                anchor + len * (d * width + Vec3::Y * y + across * t * 0.084 * (b + t * 4.).cos())
            };
            let motion = |t: f32| {
                [
                    state[0] + (0.32 - state[0]) * t,
                    phase + t * b.sin() * 0.68,
                    state[2],
                    t,
                ]
            };
            let path: [Vec3; 21] = std::array::from_fn(|j| curl(j as f32 / 20.));
            let radii: [f32; 21] = std::array::from_fn(|j| h * (0.0029 - 0.000071 * j as f32));
            tube(
                m,
                &path,
                &radii,
                4,
                &|t| mix3(dark, blue, 0.32 * t),
                CHAIN,
                &motion,
                true,
            );
            for k in 0..8 {
                let j = 6 + k * 2;
                let t = j as f32 / 20.;
                let q = path[j];
                let r = h * (0.007 + 0.002 * (b + t * 9.1).cos() + 0.004 * t.powi(6));
                let shade = mix3(ice, bloom, 0.48 + 0.39 * b.cos());
                for n in 0..=5 {
                    let normal = ray(n as f32 * TAU / 5.);
                    for (k, (y, width, color)) in [
                        (-1.4, 0., dark),
                        (-0.61, 1., shade),
                        (0.21, 0.87, shade),
                        (1.35, 0., ice),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let mid = q + (Vec3::Y * y + normal * width) * r;
                        let id = m.v(
                            mid,
                            (normal + Vec3::Y * y).normalize(),
                            color,
                            CHAIN,
                            motion(t),
                        );
                        sew(m, id, n, k, 4);
                    }
                }
            }
        }
    }
}

// Growth limits follow the swim lanes on the two sides of the arch and
// leave unbroken views through the clock, geodes and whale-fall sites.
// Choose safe roots on the actual rock first. Only taper the projecting
// tips when their maximum deflection would enter the neighbouring aisle.
#[derive(Clone, Copy)]
struct Plot {
    left: f32,
    right: f32,
    far: f32,
    near: f32,
}
impl Plot {
    fn at(x: f32, z: f32) -> Self {
        let (left, right, far, near) = if z > -375. {
            if x < -14.5 {
                (-22., -14.82, -375.4, -343.8)
            } else if x < 0. {
                (-9.29, -2.98, -374.72, -343.8)
            } else {
                (3.23, 21., -374.72, -344.)
            }
        } else if x < -11. {
            (-23., -11.41, -425., -379.54)
        } else if x > 14.4 {
            (14.52, 23., -425., -379.54)
        } else if z < -416.75 {
            (-11.8, 11.8, -419.64, -417.09)
        } else if z < -403.4 {
            (11.44, 21.8, -418.98, -403.47)
        } else if z < -392. {
            if x < 0. {
                (-12., -3.24, -403.08, -392.49)
            } else {
                (3.27, 7.36, -403.06, -395.67)
            }
        } else if z < -385. {
            if x < 0. {
                (-12.18, -8.31, -392.57, -384.82)
            } else {
                (7.73, 14.41, -391.83, -384.69)
            }
        } else if x < 0. {
            (-11.46, -3.67, -384.98, -379.59)
        } else {
            (4.48, 14.33, -384.01, -379.39)
        };
        Self {
            left,
            right,
            far,
            near,
        }
    }
    fn root(self, m: &Mb, cap: &Caps, p: Vec3) -> Vec3 {
        let x = p.x.clamp(self.left + 0.31, self.right - 0.31);
        let z = p.z.clamp(self.far + 0.31, self.near - 0.31);
        cap.root(m, x, z)
    }
    fn bend(self, m: &mut Mb, from: usize) {
        let ease = |q: f32, lo: f32, hi: f32| {
            let d = 0.22;
            if q < lo + d {
                lo + d * d / (lo + 2. * d - q)
            } else if q > hi - d {
                hi - d * d / (q - hi + 2. * d)
            } else {
                q
            }
        };
        for p in &mut m.verts[from..] {
            let w = p.sway[0];
            p.pos[0] = ease(p.pos[0], self.left + 0.68 * w, self.right - 2.08 * w);
            p.pos[2] = ease(p.pos[2], self.far + 0.30 * w, self.near - 0.30 * w);
        }
    }
}

// Hold the growing tip below the wave trough on high shelves.
fn reach(p: Vec3, h: f32) -> f32 {
    h.min((6.42 - p.y).max(0.13) * 0.89)
}

// A shallow carpet of fern-like hydroids fills the broken edges of
// the shelves. Opposing pinnules fold back over each rib and flare into
// a bright point. The whole frond follows a single current field.
fn tuft(m: &mut Mb, p: Vec3, size: f32, phase: f32) {
    let stem = hex(0x171c46);
    let leaf = mix3(hex(0x2859aa), hex(0x682990), 0.48 + 0.45 * phase.cos());
    let light = mix3(
        hex(0x52e2de),
        hex(0xe45ab6),
        smoothstep(-0.24, 0.64, phase.sin()),
    );
    for j in 0..9 {
        let a = phase + j as f32 * GOLDEN;
        let radial = ray(a);
        let side = radial.cross(Vec3::Y);
        let spread = (j as f32 / 9.).sqrt();
        let h = size * (1. - 0.39 * spread + 0.14 * (a * 7.3).cos());
        let axis = |t: f32| {
            let lift = t - 0.12 - spread * 0.37 * t * t;
            let bend = spread * (0.67 * t + 0.68 * t * t);
            p + h * (Vec3::Y * lift + radial * bend + side * (0.21 * t * (a + 4.2 * t).sin()))
        };
        for k in 0..10 {
            let t = k as f32 / 9.;
            let q = axis(t);
            let tint = mix3(stem, leaf, t);
            let state = motion(t, a, h * 0.14, 0.11 + 0.42 * t * t);
            for (i, s) in [-1., 1.].into_iter().enumerate() {
                let id = m.v(
                    q + side * h * s * (0.037 - 0.029 * t),
                    radial,
                    tint,
                    PEN,
                    state,
                );
                sew(m, id, k, i, 2);
            }
        }
        for k in 2..9 {
            let t = k as f32 / 9.;
            let tangent = (axis(t + 0.07) - axis(t - 0.07)).normalize();
            let n = tangent.cross(side).normalize();
            let q = axis(t);
            let reach = h * (0.22 - 0.11 * t + 0.052 * (a + 4.8 * t).sin());
            for sign in [-1., 1.] {
                let direction = side * sign;
                let mid = q + reach * (direction * 0.61 + tangent * 0.36);
                let end = q + reach * (direction + tangent * 1.06 + n * 0.19);
                let k = m.v(q, n, stem, PEN, motion(t, a, h * 0.14, 0.06));
                m.v(
                    mid - tangent * reach * 0.21,
                    n,
                    leaf,
                    PEN,
                    motion(t, a, h * 0.14, 0.32),
                );
                m.v(end, n, light, PEN, motion(t, a, h * 0.14, 0.83));
                m.v(
                    mid + tangent * reach * 0.21,
                    n,
                    leaf,
                    PEN,
                    motion(t, a, h * 0.14, 0.42),
                );
                m.quad(k, k + 1, k + 2, k + 3);
            }
        }
    }
}

// Short pendant chains rise out of the carpet. Their signal travels in
// thread order so that each pearl lights up after the one below it.
fn fireflies(m: &mut Mb, p: Vec3, h: f32, a: f32) {
    let dark = hex(0x172061);
    let turquoise = hex(0x66e4ff);
    let violet = hex(0xdd6dff);
    let d = ray(a);
    let side = d.cross(Vec3::Y);
    let path: [Vec3; 19] = std::array::from_fn(|i| {
        let t = i as f32 / 18.;
        let height = 1.46 * t - 0.73 * t * t + 0.17 * (5.9 * t).sin() - 0.065;
        let turn = t * t + 0.113 * t * (t * 7.3 + a).cos();
        p + h * (Vec3::Y * height + d * turn + side * 0.31 * t * (a + 6.4 * t).cos())
    });
    let state = |t: f32| motion(t, a, h * 0.17, t);
    tube(
        m,
        &path,
        &[0.009 * h; 19],
        4,
        &|_| dark,
        CHAIN,
        &state,
        true,
    );
    for j in 7..=18 {
        let q = path[j];
        let t = j as f32 / 18.;
        let hue = mix3(turquoise, violet, 0.49 + 0.44 * (a + t * 3.97).cos());
        let r = h * (0.028 + 0.013 * (a + t * 17.61).cos() + 0.012 * t);
        for i in 0..=5 {
            let n = ray(i as f32 * TAU / 5.);
            for (k, (y, w, col)) in [
                (-1.59, 0., dark),
                (-0.42, 0.91, hue),
                (0.44, 1., hue),
                (1.21, 0., turquoise),
            ]
            .into_iter()
            .enumerate()
            {
                let id = m.v(
                    q + r * (n * w + Vec3::Y * y),
                    (n + Vec3::Y * y).normalize(),
                    col,
                    CHAIN,
                    state(t),
                );
                sew(m, id, i, k, 4);
            }
        }
    }
}

fn fringe(m: &mut Mb, bed: &Caps, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x2ee703);
    let ledges = [
        (-15.78, -345.8, 1.66),
        (-16.57, -346.71, 1.64),
        (-16.74, -347.98, 1.82),
        (-15.95, -348.61, 1.47),
        (-15.35, -349.82, 1.29),
        (-15.62, -351.57, 1.93),
        (-16.35, -352.17, 2.28),
        (-15.47, -353.79, 1.76),
        (-15.62, -355.52, 1.52),
        (-16.12, -356.68, 2.13),
        (-15.36, -357.56, 1.29),
        (-15.48, -359.21, 1.34),
        (-7.32, -346.57, 1.54),
        (-8.33, -347.65, 1.46),
        (-8.74, -348.57, 1.58),
        (-7.93, -349.18, 1.83),
        (-8.49, -351.61, 1.53),
        (-7.68, -352.34, 1.64),
        (-8.62, -354.15, 1.83),
        (-8.16, -355.08, 1.73),
        (-8.74, -357.67, 1.54),
        (-15.33, -364.8, 1.17),
        (-15.56, -367.58, 1.64),
        (-15.63, -369.96, 1.81),
        (-8.48, -364.35, 1.41),
        (-8.81, -367.26, 1.39),
        (-8.33, -370.26, 1.82),
        (-8.35, -373.29, 1.37),
        (-6.09, -373.98, 1.45),
        (-4.53, -374.14, 1.06),
        (-4.1, -384.61, 1.35),
        (-4.61, -384.5, 1.14),
        (-5.27, -384.37, 1.31),
        (-6.09, -382.33, 1.17),
        (-6.59, -382.15, 0.91),
        (-7.97, -382.58, 1.03),
        (4.94, -383.68, 1.68),
        (5.35, -383.43, 1.64),
        (5.97, -383.37, 1.36),
        (6.46, -382.56, 0.97),
        (7.43, -382.91, 1.23),
        (7.86, -383.31, 1.21),
        (8.23, -386.54, 1.06),
        (8.39, -387.64, 1.28),
        (8.47, -388.67, 1.16),
        (8.77, -389.47, 1.44),
        (9.67, -389.65, 0.92),
        (-8.82, -386.63, 1.12),
        (-8.94, -389.1, 1.16),
        (-9.17, -390.57, 1.41),
        (-8.69, -391.66, 0.98),
        (-4.22, -393.53, 1.29),
        (-4.93, -394.07, 1.47),
        (-5.61, -394.61, 1.17),
        (4.24, -395.99, 1.29),
        (4.72, -396.48, 1.43),
        (5.85, -396.32, 1.26),
        (6.64, -396.02, 1.21),
        (6.91, -397.19, 1.32),
        (4.13, -397.67, 1.31),
        (-4.35, -401.64, 1.82),
        (-4.99, -402.59, 1.62),
        (-5.67, -402.53, 1.37),
        (3.64, -402.55, 1.43),
        (4.57, -402.16, 1.82),
        (5.34, -402.6, 1.66),
        (-12.11, -404.29, 1.73),
        (-12.66, -405.25, 1.29),
        (-12.26, -406.54, 1.51),
        (12.01, -406.72, 1.72),
        (12.87, -407.66, 1.46),
        (12.1, -409.13, 1.48),
        (-3.64, -418.13, 1.72),
        (4.17, -418.61, 1.38),
    ];
    for (x, z, h) in ledges {
        let first = m.verts.len();
        let plot = Plot::at(x, z);
        let p = plot.root(m, bed, v(x, 0., z));
        let a = rng.range(0., TAU);
        let d = ray(a) * h * 0.43;
        let q = plot.root(m, bed, p + d);
        tuft(m, p, reach(p, h * 0.89), a);
        tuft(m, q, reach(q, h * 0.61), a + 1.58);
        let foot = plot.root(m, bed, p - d * 0.39);
        fireflies(m, foot, reach(foot, h * 1.27), a + 1.03);
        plot.bend(m, first);
    }
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let bed = Caps::new(m);
    let begin = m.idx.len();
    let mut rng = Rng::new(seed ^ 0x854691a1);
    // Three different depths on either side of the entrance. The tallest
    // stalks stand behind each small patch of glass, away from the viewer.
    let banks = [
        (-5.51, -384.32, 4.74, 0.43),
        (5.63, -383.54, 4.13, 2.68),
        (-7.34, -381.36, 4.83, 0.71),
        (7.61, -381.68, 4.94, 2.64),
        (-9.69, -388.31, 3.86, 0.44),
        (9.42, -387.94, 4.27, 2.3),
        (-7.27, -396.79, 4.53, 0.96),
        (5.31, -398.31, 3.72, 2.46),
        (-12.97, -383.34, 3.49, 0.76),
        (15.28, -385.26, 3.42, 2.06),
        (-12.97, -395.04, 3.66, 0.36),
        (-13.78, -406.31, 3.68, 0.67),
        (13.98, -414.07, 3.84, 2.4),
        (-13.61, -417.12, 4.16, 0.29),
        (-5.37, -418.46, 5.03, 0.08),
        (7.48, -418.32, 4.81, 2.91),
    ];
    for (i, (x, z, size, direction)) in banks.into_iter().enumerate() {
        let start = m.verts.len();
        let plot = Plot::at(x, z);
        let p = plot.root(m, &bed, v(x, 0., z));
        let a = rng.range(0., TAU);
        let dir = ray(direction);
        let across = dir.cross(Vec3::Y);
        let spread = (size * 0.27_f32).min(1.16);
        let foot = |m: &Mb, u: f32, w: f32| plot.root(m, &bed, p + spread * (dir * u + across * w));
        let yaw = if x > 0. { 0.68 } else { 2.57 };
        // The strands bend away from the sights. The small polyps in
        // front fan out toward the camera and stay visible from below.
        garland(
            m,
            p,
            reach(p, size * 1.13),
            yaw,
            a,
            matches!(i, 0 | 1 | 4 | 7),
        );
        for (j, (u, w, length)) in [
            (-0.96, 0.47, 0.93),
            (-0.82, -0.47, 0.67),
            (0.18, -0.87, 0.71),
        ]
        .into_iter()
        .enumerate()
        {
            let q = foot(m, u, w);
            quill(
                m,
                q,
                reach(q, size * length),
                yaw + 0.74 * j as f32 - 0.61,
                i * 3 + j,
            );
        }
        for (j, (u, w, length)) in [(0.19, 0.22, 0.37), (-0.19, 0.96, 0.49), (0.42, 0.64, 0.24)]
            .into_iter()
            .enumerate()
        {
            let q = foot(m, u, w);
            basket(m, q, reach(q, size * length), a + j as f32 * GOLDEN);
        }
        for (j, (u, w, length)) in [
            (0.84, -0.11, 0.51),
            (0.67, -0.71, 0.28),
            (1.12, 0.49, 0.19),
            (1.09, -0.24, 0.23),
        ]
        .into_iter()
        .enumerate()
        {
            let q = foot(m, u, w);
            umbrella(m, q, reach(q, size * length), a + GOLDEN * j as f32, j == 0);
        }
        plot.bend(m, start);
    }

    // The first baskets grow singly along the route from Ember. Each
    // ledge farther down carries more light and longer, suspended chains.
    let edges = [
        (-15.73, -346.36, 0.73),
        (-8.47, -349.76, 0.92),
        (-16.54, -353.91, 1.36),
        (-8.73, -356.13, 1.58),
        (-16.04, -361.94, 1.86),
        (-8.54, -365.7, 2.12),
        (-6.34, -370.15, 2.31),
        (-16.84, -371.48, 2.29),
        (-8.32, -373.87, 2.86),
        (4.51, -373.08, 3.35),
        (10.24, -372.3, 3.08),
        (14.44, -380.17, 3.56),
        (-6.75, -382.63, 2.07),
        (6.08, -382.29, 2.27),
        (-8.87, -386.56, 2.17),
        (8.67, -386.26, 2.63),
        (-10.11, -390.62, 2.49),
        (10.21, -389.54, 2.29),
        (-8.74, -394.77, 2.16),
        (-5.54, -395.53, 2.47),
        (5.98, -396.74, 2.16),
        (5.14, -400.26, 2.17),
        (-7.36, -398.88, 2.67),
        (-4.42, -400.47, 2.12),
        (-14.44, -390.87, 3.31),
        (16.52, -390.68, 3.62),
        (-15.23, -400.88, 3.27),
        (16.41, -400.27, 3.29),
        (-12.47, -411.77, 3.54),
        (12.53, -408.56, 3.83),
        (-8.24, -418.5, 2.62),
        (1.73, -418.38, 3.09),
    ];
    for (i, (x, z, size)) in edges.into_iter().enumerate() {
        let start = m.verts.len();
        let plot = Plot::at(x, z);
        let p = plot.root(m, &bed, v(x, 0., z));
        if p.y > 5.58 {
            continue;
        }
        let a = rng.range(0., TAU);
        let r = size * 0.29;
        if i >= 2 {
            quill(m, p, reach(p, size), a, i + 1);
        }
        let q = plot.root(m, &bed, p + ray(a) * r);
        basket(m, q, reach(q, size * 0.52), a + 1.74);
        let q = plot.root(m, &bed, p + ray(a + 0.83) * r);
        umbrella(m, q, reach(q, size * 0.38), a, false);
        if i > 4 {
            let q = plot.root(m, &bed, p + ray(a + 2.39) * r);
            umbrella(m, q, reach(q, size * 0.57), a + 1.63, false);
            let q = plot.root(m, &bed, p + ray(a + 4.81) * r);
            if i % 3 == 0 {
                garland(m, q, reach(q, size * 1.31), a + 1.79, a, false);
            } else {
                quill(m, q, reach(q, size * 0.74), a + 2.94, i + 3);
            }
        }
        plot.bend(m, start);
    }
    fringe(m, &bed, seed);
    debug_assert!((m.idx.len() - begin) / 3 < 600_000);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midnight_choir_keeps_the_arch_and_dive_lanes_free_at_peak_sway() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 7);
        eprintln!("Abyss gardens: {} triangles", m.idx.len() / 3);
        assert!(m.idx.len() / 3 < 600_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for q in m.verts {
            let p = Vec3::from(q.pos);
            let w = q.sway[0];
            assert!(p.is_finite() && Vec3::from(q.nrm).is_normalized());
            assert!((0. ..=0.34).contains(&w));
            let x0 = p.x - 0.68 * w;
            let x1 = p.x + 2.08 * w;
            let z0 = p.z - 0.3 * w;
            let z1 = p.z + 0.3 * w;
            let clears = |left: f32, right: f32, far: f32, near: f32| {
                x1 < left || x0 > right || z1 < far || z0 > near
            };
            assert!(clears(-14.4, -9.6, -378., -341.), "arch {p:?}");
            assert!(clears(-14., 2., -379., -375.), "crossing {p:?}");
            assert!(clears(-2.7, 2.7, -401., -375.), "central {p:?}");
            assert!(clears(-11., 11., -424., -420.), "rear {p:?}");
            assert!(clears(-10.1, 10.1, -416.5, -403.5), "whale {p:?}");
            assert!(clears(7.7, 14., -401., -393.), "crystal {p:?}");
            for (x, z, r) in [(-4.65_f32, -388.7_f32, 3.35), (4.2, -387.6, 3.25)] {
                assert!(
                    (x - x.clamp(x0, x1)).hypot(z - z.clamp(z0, z1)) > r,
                    "display {p:?}"
                );
            }
        }
    }
}
