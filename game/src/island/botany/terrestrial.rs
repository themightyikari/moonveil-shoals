//! Seeded vegetation on the island rims. The woody canopy and herb layer have
//! separate random streams so changing a flower never moves the next tree.
use super::super::upland::{reserve, sample, Habitat};
use super::*;
use crate::util::{smoothstep as ramp, vnoise2};
mod banks;
mod canopy;
mod copse;
mod grotto;
mod groves;
mod litter;
mod province_plants;
mod stands;
mod understory;
mod verges;
mod woodland;
pub(super) fn verges(m: &mut Mesh, spec: world::Spec) {
    for isle in atoll::islands_for(spec.seed, spec.generator) {
        verges::plant(m, isle);
        if spec.generator >= 11 {
            copse::populate(m, isle);
        }
    }
}

const CROWN: u64 = 0x4252414e43484553;
const GROUND: u64 = 0x5345454442414e4b;
const CANOPY_VERTS: usize = 401_000;
const PATCH_VERTS: usize = 310_000;
const BROAD: f32 = 1.;
const NEEDLE: f32 = 2.;
const PETAL: f32 = 3.;

// Seedlings from one parent often share the same habit. Use the same
// three inherited forms inside a small colony without consuming any of
// the layout RNG. A minority of plants cross the colony boundary.
fn variety(p: Vec3, family: u32) -> usize {
    let patch = vnoise2(p.x * 0.38, p.z * 0.38, family);
    let individual = vnoise2(p.x * 5.14 + p.y * 0.73, p.z * 6.31, family ^ 0xab84ef);
    let v = 0.67 * patch + 0.33 * individual;
    if v < 0.407 {
        0
    } else if v > 0.593 {
        2
    } else {
        1
    }
}

// UVs follow the leaf, including in wind. Surface sway is measured from
// the attachment point, not from a globally fixed height.
fn node(m: &mut Mesh, p: Vec3, n: Vec3, c: Vec3, style: f32, x: f32, t: f32, motion: f32) -> u32 {
    let k = m.v(p, n, c, LEAF, motion);
    m.motion([x, t, style, -7.]);
    k
}

// A folded leaf with a slightly asymmetrical profile. The ridge catches
// narrow glints even when the whole crown is in shadow.
fn lamina(
    m: &mut Mesh,
    p: Vec3,
    delta: Vec3,
    breadth: Vec3,
    arch: f32,
    c: Vec3,
    style: f32,
    flex: f32,
) {
    let across = breadth.normalize_or_zero();
    let mut n = delta.cross(across).normalize_or_zero();
    if n == Vec3::ZERO {
        return;
    }
    if n.y < 0. {
        n = -n;
    }
    let center = p + delta * 0.44 + Y * arch;
    let ridge = center + n * (breadth.length() * 0.22);
    let l = (n - 0.41 * across).normalize_or_zero();
    let r = (n + 0.41 * across).normalize_or_zero();
    let t = delta.normalize_or_zero();
    let k = node(
        m,
        p,
        (n - t * 0.25).normalize_or_zero(),
        c * 0.55,
        style,
        0.,
        0.,
        flex * 0.14,
    );
    node(
        m,
        center - breadth,
        l,
        c * 0.79,
        style,
        -1.,
        0.44,
        flex * 0.61,
    );
    node(m, ridge, n, c * 1.035, style, 0., 0.44, flex * 0.61);
    node(
        m,
        center + breadth,
        r,
        c * 0.89,
        style,
        1.,
        0.44,
        flex * 0.61,
    );
    let tip = node(
        m,
        p + delta,
        (n + t * 0.47).normalize_or_zero(),
        c * 1.08,
        style,
        0.,
        1.,
        flex,
    );
    if style == NEEDLE {
        m.tri(k, k + 1, k + 2);
        m.tri(k, k + 2, k + 3);
        m.tri(k + 1, tip, k + 2);
        m.tri(k + 2, tip, k + 3);
    } else {
        let q = p + delta * 0.79 + Y * (arch * 0.65);
        let width = if style == PETAL { 0.98 } else { 0.61 };
        let i = node(
            m,
            q - breadth * width,
            l,
            c * 0.91,
            style,
            -width,
            0.79,
            flex * 0.86,
        );
        node(
            m,
            q + breadth * width,
            r,
            c * 0.94,
            style,
            width,
            0.79,
            flex * 0.86,
        );
        m.tri(k, k + 1, k + 2);
        m.tri(k, k + 2, k + 3);
        m.quad(k + 1, i, tip, k + 2);
        m.quad(k + 2, tip, i + 1, k + 3);
    }
}

// Make a fine, tapered rachis or a grass blade. Keeping a single joint at
// the tip lets many wind-tossed blades share a small geometry budget.
fn ribbon(m: &mut Mesh, p: Vec3, q: Vec3, wide: Vec3, curve: Vec3, color: Vec3, flex: f32) {
    let mid = p.lerp(q, 0.54) + curve;
    let mut n = (q - p).cross(wide).normalize_or_zero();
    if n == Vec3::ZERO {
        return;
    }
    if n.y < 0. {
        n = -n
    }
    let tip = (n + (q - mid).normalize_or_zero() * 0.5).normalize_or_zero();
    let k = node(m, p - wide * 0.71, n, color * 0.38, NEEDLE, -1., 0., 0.);
    node(m, p + wide * 0.71, n, color * 0.47, NEEDLE, 1., 0., 0.);
    node(
        m,
        mid + wide,
        n,
        color * 0.86,
        NEEDLE,
        1.,
        0.54,
        flex * 0.48,
    );
    node(
        m,
        mid - wide,
        n,
        color * 0.73,
        NEEDLE,
        -1.,
        0.54,
        flex * 0.48,
    );
    node(m, q, tip, color, NEEDLE, 0., 1., flex);
    m.quad(k, k + 1, k + 2, k + 3);
    m.tri(k + 3, k + 2, k + 4);
}

// A flower stalk must remain visible edge-on, especially where a
// cliff blossom sits in silhouette against the sky.
fn pedicel(m: &mut Mesh, p: Vec3, q: Vec3, radius: f32, pigment: Vec3, flex: f32) {
    if p.distance_squared(q) < 0.0000001 {
        return;
    }
    let first = m.vtx.len();
    pipe(m, 5, LEAF, 2, |t| {
        (
            p.lerp(q, t),
            radius * (1. - 0.35 * t),
            pigment * (0.72 + 0.38 * t),
            flex * t,
        )
    });
    for (i, v) in m.vtx[first..].iter_mut().enumerate() {
        let u = (i % 5) as f32 * 0.5 - 1.;
        let t = ((i / 5) as f32 * 0.5).min(1.);
        v.motion = [u, t, NEEDLE, -7.];
    }
}

fn flower(m: &mut Mesh, p: Vec3, size: f32, color: Vec3, a: f32) {
    let tilt = ray(a) * 0.34;
    let race = variety(p, 0x424c4f4f);
    // Nodding bells, broad cups and a star with shallow rays.
    let petals = [4, 5, 6][race];
    let rise = [0.93, 0.41, 0.055][race];
    let width = [0.62, 0.51, 0.31][race];
    for k in 0..petals {
        let d = ray(a + k as f32 * TAU / petals as f32);
        let v = d * [0.74, 1., 1.18][race] + Y * (rise + d.dot(tilt));
        canopy::curled(
            m,
            p,
            v * size,
            d.cross(Y) * (size * width),
            size * [0.08, 0.14, 0.31][race],
            color.lerp(rgb([0xe84f9b, 0xffc96c, 0xfaeee5][race]), 0.22),
            PETAL,
            0.14,
        );
    }
    let mut first = 0;
    let top = node(
        m,
        p + Y * (size * 0.29),
        Y,
        rgb(0xffec86) * 1.24,
        PETAL,
        0.,
        0.52,
        0.10,
    );
    for k in 0..5 {
        let d = ray(a + k as f32 * TAU / 5.);
        let i = node(
            m,
            p + (d * 0.32 + Y * 0.10) * size,
            (Y + d).normalize(),
            rgb(0xff982e),
            PETAL,
            1.,
            0.39,
            0.10,
        );
        if k == 0 {
            first = i
        } else {
            m.tri(top, i, i - 1)
        }
    }
    m.tri(top, first, first + 4);
}

// Pinnate fronds, either growing from a floor rosette or a tree fern.
// Paired leaflets incline towards the tip and curl down as they mature.
fn fern(m: &mut Mesh, p: Vec3, h: f32, tree: bool, g: &mut Rng) {
    m.grow_at(p, |m| {
        if tree && world::active().generator >= 10 {
            canopy::brake(m, p, h * 1.21, true, g);
            return;
        }
        let phase = TAU * g.f32();
        let count = if tree { 12 } else { 5 };
        let pairs = if tree { 11 } else { 6 };
        let tint = rgb([0x95d848, 0x6fcb60, 0x49bc8c, 0x9dc44c][g.below(4)]);
        for f in 0..count {
            let d = ray(phase + f as f32 * GOLD + g.sym() * 0.13);
            let side = d.cross(Y);
            let age = f as f32 / count as f32;
            let length = h * g.range(0.77, 1.16);
            let drop = if tree {
                -0.72 + 1.32 * age
            } else {
                0.11 + 0.76 * age
            };
            let sun = tint.lerp(rgb(0xdff277), age * 0.49);
            let color = rgb(0x115734).lerp(sun, 0.12 + age * 0.72);
            let end = (d * (1. - age.powi(4) * 0.45) + Y * drop) * length;
            let arc = Y * length * 0.49;
            let path = |t: f32| p + end * t + arc * 4. * t * (1. - t);
            for pair in 0..pairs {
                let a = pair as f32 / pairs as f32;
                let b = (pair + 1) as f32 / pairs as f32;
                ribbon(
                    m,
                    path(a),
                    path(b),
                    side * (0.013 * length * (1. - a * 0.76)),
                    Vec3::ZERO,
                    sun * 0.77,
                    0.12,
                );
                let t = 0.11 + 0.86 * a;
                let q = path(t);
                let len = length * (0.04 + 0.17 * (t * PI).sin().powf(0.81));
                let along = (path(t + 0.01) - q).normalize_or_zero();
                for sign in [-1., 1.] {
                    let delta = (side * sign + along * 0.56 - Y * (0.31 + g.sym() * 0.12)) * len;
                    lamina(
                        m,
                        q,
                        delta,
                        along * (length * 0.52 / pairs as f32),
                        len * 0.11,
                        color.lerp(sun, t * 0.45),
                        NEEDLE,
                        0.17,
                    );
                }
            }
        }
    });
}

#[derive(Copy, Clone, PartialEq)]
enum Species {
    Fig,
    RainTree,
    OrchidTree,
    Fern,
    Palm,
}

// Spreading buttresses grow toward points of contact with the actual slope.
// Reject roots over empty air on a cliff. The raised shoulders taper into
// the ground without ending in a visible cut cylinder.
fn buttress(m: &mut Mesh, p: Vec3, d: Vec3, h: f32, r: f32, bark: Vec3) {
    let end = p + d * (r * 4.8);
    // The root is solid up to shoulder height by the bole. A trunk that
    // passes the path clearance check can still reach across the trail.
    if let Some(island) = atoll::near(world::active().seed, p.x, p.z) {
        for t in [0.43, 1.] {
            let (u, v) = island.local(p.lerp(end, t));
            if reserve(island, u, v) {
                return;
            }
        }
    }
    let (toe, n) = terrain::bed_contact(end.x, end.z);
    if n.y < 0.46 || (toe.y - p.y).abs() > 1.1 {
        return;
    }
    let a = p + Y * h * 0.21;
    let b = toe - Y * r * 0.41;
    let mid = p + Y * (r * 0.28) + d * (r * 0.83);
    pipe(m, 7, BARK, 7, |t| {
        let q = a.lerp(mid, t).lerp(mid.lerp(b, t), t);
        let rad = r * (0.68 - 0.48 * t + 0.14 * (t * PI).sin());
        (q, rad, bark.lerp(rgb(0x49603a), t * 0.68), 0.64 + t * 0.19)
    });
}

fn spray(m: &mut Mesh, p: Vec3, d: Vec3, r: f32, tint: Vec3, flowering: bool, g: &mut Rng) {
    let phi = g.f32() * TAU;
    for i in 0..10 {
        let l = ray(phi + i as f32 * GOLD + g.sym() * 0.13);
        let elevation = i as f32 / 10.;
        let edge = l * 0.81 + d * 0.27;
        let axis = edge + Y * (-0.37 + elevation * 1.19 + 0.16 * g.sym());
        let len = g.range(0.72, 1.19) * r;
        let tip =
            tint.lerp(rgb(0xa6d852), 0.19 * elevation + 0.09 * g.f32()) * (0.51 + 0.59 * elevation);
        lamina(
            m,
            p,
            axis * len,
            l.cross(Y) * len * g.range(0.28, 0.48),
            len * 0.17,
            tip,
            BROAD,
            g.range(0.43, 0.69),
        );
        if (i == 6 || i == 9) && flowering {
            flower(
                m,
                p + axis * len,
                0.19 * r,
                rgb(0xff8d91).lerp(rgb(0xed40a1), g.f32()),
                phi,
            );
        }
    }
}

fn tree(m: &mut Mesh, p: Vec3, n: Vec3, h: f32, kind: Species, g: &mut Rng) {
    use Species::*;
    let old = m.vtx.len();
    let phase = g.f32() * TAU;
    let lean = (ray(phase) + n.with_y(0.) * 0.92).normalize_or_zero();
    if kind == Palm {
        let slope = lean * g.range(0.10, 0.28);
        // Reconstruct the same low stem the palm generator uses.
        let mut clone = g.clone();
        let radial = ray(clone.f32() * TAU);
        palm_mesh(m, p, h, slope, g);
        if m.vtx.len() == old {
            return;
        }
        for k in 0..10 {
            let t = k as f32 * 0.31 / h;
            m.block(
                p + Y * ((t - 0.041) * h)
                    + slope * h * (1.1 * t * t - 0.1 * t)
                    + radial * (t * PI).sin() * 0.044 * h,
                (h * 0.0148).clamp(0.105, 0.254),
            );
        }
    } else {
        let shrub = kind == Fern;
        let r = h * match kind {
            Fig => 0.041,
            Fern => 0.044,
            OrchidTree => 0.029,
            _ => 0.027,
        };
        let bend = lean.cross(Y) * g.range(-0.047, 0.047);
        let axis =
            |t: f32| p + Y * (t - 0.03) * h + (lean * 0.095 * t * t + bend * (PI * t).sin()) * h;
        let stem = g.below(3);
        let bark = if shrub {
            rgb(0x523622)
        } else {
            rgb([0x694735, 0x776049, 0x886545][stem])
        };
        let top = if shrub { 1. } else { 0.93 };
        let min_y = 0.04;
        let rings = if shrub { 17 } else { 21 };
        let sides = if shrub { 8 } else { 12 };
        let base = m.vtx.len() as u32;
        for k in 0..=rings {
            let t = top * k as f32 / rings as f32;
            let center = axis(t);
            let flare = 0.42 * (-t * 14.).exp();
            let width = r * (1. + flare - if shrub { t * 0.29 } else { t * t * 0.98 });
            let pitch = (axis(t + 0.01) - center).normalize_or_zero();
            for j in 0..sides {
                let f = j as f32 * TAU / sides as f32;
                let q = ray(f);
                let ripple = (f * 5. + phase + t * 4.6).cos();
                let knuckle = (k % 2) as f32 * if shrub { 0.22 } else { 0.04 };
                let rad = width * (1. + ripple * (0.11 + flare) + knuckle);
                let normal =
                    (q - pitch * q.dot(pitch) + q.cross(Y) * ripple * 0.18 + Y * flare * 0.7)
                        .normalize_or_zero();
                let moss = (0.25 + 0.5 * q.z + 0.21 * (phase + f * 2. + t * 10.).sin()).max(0.)
                    * ramp(0.55, 0.10, t);
                let color = bark.lerp(rgb(0x5d8131), moss) * (0.93 + 0.14 * ripple - knuckle);
                let v = m.v(center + q * rad, normal, color, BARK, 0.64 + 0.34 * t);
                if k > 0 {
                    let next = base + k * sides + (j + 1) % sides;
                    m.quad(v - sides, v, next, next - sides);
                }
            }
        }
        let cap = m.v(axis(top), Y, bark, BARK, 0.97);
        let crown = base + sides * rings;
        for j in 0..sides {
            m.tri(cap, crown + (j + 1) % sides, crown + j);
        }
        let samples = (h * top / (r * 1.58)).ceil() as usize;
        for k in 0..samples {
            let t = min_y + (top - min_y) * k as f32 / samples as f32;
            m.block(axis(t), r * (1. - 0.83 * t * t));
        }
        if shrub {
            fern(m, axis(1.), h * 0.55, true, g);
        } else {
            let fig = kind == Fig;
            if fig {
                for k in 0..6 {
                    buttress(m, p, ray(phase + k as f32 * GOLD), h, r, bark);
                }
            }
            let ink = match kind {
                Fig => [0x246943, 0x357d42, 0x427c35],
                RainTree => [0x67843a, 0x648c29, 0x739841],
                _ => [0x347c4a, 0x739d34, 0x438644],
            };
            let tint = rgb(ink[g.below(3)]);
            let limbs = if fig { 8 } else { 7 };
            let span = h * match kind {
                RainTree => 0.32,
                Fig => 0.26,
                _ => 0.31,
            };
            for limb in 0..limbs {
                let f = limb as f32 / limbs as f32;
                let d = ray(phase + GOLD * limb as f32 + g.sym() * 0.24);
                let start = axis(0.34 + f * 0.47);
                let forward = (0.94 + g.sym() * 0.12) * (1. - 0.71 * f.powi(3));
                let height = if kind == RainTree {
                    0.83 + 0.13 * f
                } else {
                    0.61 + 0.36 * f
                };
                let tip = axis(height) + d * (span * forward);
                let crook = start.lerp(tip, 0.49) + d * span * 0.16 - Y * (h * 0.08);
                let arm = |t: f32| start.lerp(crook, t).lerp(crook.lerp(tip, t), t);
                pipe(m, 6, BARK, 5, |t| {
                    (
                        arm(t),
                        r * (0.59 - 0.51 * t),
                        bark * (0.85 + 0.17 * t),
                        0.76 + 0.20 * t,
                    )
                });
                for k in 0..3 {
                    let axis = ray((d.z.atan2(d.x)) + (k as f32 - 1.) * 1.26);
                    let foot = arm(if k == 1 { 0.93 } else { 0.66 });
                    let q = foot + (axis * 0.38 + Y * g.range(0.08, 0.28)) * span;
                    twig(m, foot, q, r * 0.21, r * 0.037, bark, bark * 0.89, BARK);
                    spray(
                        m,
                        q,
                        axis,
                        span * g.range(0.32, 0.43),
                        tint,
                        kind == OrchidTree && g.chance(0.59),
                        g,
                    );
                }
                if fig && g.chance(0.38) {
                    let q = arm(0.76);
                    for _ in 0..3 {
                        let a = q + ray(g.f32() * TAU) * 0.05;
                        let b = a - Y * g.range(0.64, 2.26);
                        twig(m, a, b, 0.023, 0.009, bark * 0.71, bark * 0.53, BARK);
                    }
                }
            }
            spray(m, axis(top), lean, span * 0.42, tint, kind == OrchidTree, g);
        }
    }
    for v in &mut m.vtx[old..] {
        if v.mat == BARK {
            v.motion[3] = -8.;
        } else if v.mat == LEAF && v.motion[3] == 0. {
            // Palm pinnae use the legacy, jointed geometry.
            v.motion = [0.71, v.aux, 2., -7.];
        }
    }
}

// Accordion folds run from one petiole to an irregular, split margin.
// The lowest leaves droop, leaving the young central spear in the light.
fn fan_palm(m: &mut Mesh, p: Vec3, h: f32, tint: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x46414e);
        let phase = g.f32() * TAU;
        let green = rgb([0x488f43, 0x499878, 0x84ab36][g.below(3)]).lerp(tint, 0.32);
        for i in 0..5 {
            let age = i as f32 / 4.;
            let d = ray(phase + GOLD * i as f32);
            let side = d.cross(Y);
            let size = h * g.range(0.81, 1.16);
            let q = p + (d * (0.57 - 0.44 * age) + Y * (0.33 + 0.41 * age)) * size;
            let axis = (d * (1. - age * 0.67) + Y * (age - 0.13)).normalize();
            let up = axis.cross(side).normalize();
            let base = green.lerp(rgb(0xc6d957), age * 0.47);
            ribbon(m, p, q, side * 0.025 * size, d * size * 0.024, base, 0.08);
            let hub = node(m, q, up, base * 0.46, BROAD, 0., 0., 0.08);
            let folds = 6 + g.below(3);
            for j in 0..=folds * 2 {
                let a = (j as f32 / folds as f32 - 1.) * [0.81, 1.19, 1.56][form];
                let outer = j % 2 == 0;
                let radial = axis * a.cos() + side * a.sin();
                let depth = if outer { 0.035 } else { -0.012 };
                let blade =
                    (radial + up * depth) * size * ([0.68, 0.55, 0.48][form] - 0.072 * a * a);
                let end = if outer {
                    g.range(0.94, 1.1)
                } else {
                    g.range(0.72, 0.88) * [0.69, 0.94, 1.04][form]
                };
                let n = (up + radial.cross(up) * if outer { 0.24 } else { -0.29 }).normalize();
                let ink = base * if outer { 1.06 } else { 0.78 };
                let x = if outer { 0. } else { 1. };
                let k = node(
                    m,
                    q + blade * 0.53 + Y * size * 0.044,
                    n,
                    ink * 0.74,
                    BROAD,
                    x,
                    0.5,
                    0.19,
                );
                node(
                    m,
                    q + blade * end - Y * size * (0.12 - 0.067 * age),
                    n,
                    ink,
                    BROAD,
                    x,
                    end.min(1.),
                    0.43,
                );
                if j > 0 {
                    m.tri(hub, k - 2, k);
                    m.quad(k - 2, k - 1, k + 1, k);
                }
            }
        }
    });
}

// Peltate leaves with two backwards-facing lobes. The pale tissue in each
// fork carries on into the central vein rather than outlining the leaf.
fn elephant_ear(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    m.grow_at(p, |m| {
        if world::active().generator >= 9 {
            return banks::shield(m, p, h, g);
        }
        let phase = g.f32() * TAU;
        let (dark, heart) = [
            (0x1a6948, 0xa5c961),
            (0x286153, 0x7dc99a),
            (0x4c3751, 0xc27874),
            (0x4e812c, 0xffeb8b),
        ][g.below(4)];
        for j in 0..6 {
            let d = ray(phase + j as f32 * GOLD);
            let side = d.cross(Y);
            let t = j as f32 / 5.;
            let s = h * g.range(0.65, 1.14);
            let q = p + (d * (0.41 - 0.23 * t) + Y * (0.39 + 0.43 * t)) * s;
            let ink = rgb(dark) * (0.79 + 0.55 * t);
            let vein = rgb(heart);
            ribbon(m, p, q, side * s * 0.022, -d * s * 0.052, ink, 0.08);
            let axis = d + Y * (0.47 * t - 0.22);
            let n = axis.cross(side).normalize();
            let hub = node(m, q, n, vein, BROAD, 0., 0., 0.08);
            let center = node(
                m,
                q + axis * s * 0.26 + Y * s * 0.04,
                n,
                vein.lerp(ink, 0.68),
                BROAD,
                0.,
                0.47,
                0.17,
            );
            let end = node(
                m,
                q + axis * s * 0.65 - Y * s * 0.18,
                (n + d * 0.47).normalize(),
                ink * 1.05,
                BROAD,
                0.,
                1.,
                0.34,
            );
            for sign in [-1., 1.] {
                let across = side * sign;
                let n = (n + across * 0.24).normalize();
                let a = node(
                    m,
                    q + (across * 0.15 - axis * 0.16 + Y * 0.04) * s,
                    n,
                    ink * 0.68,
                    BROAD,
                    sign * 0.58,
                    0.,
                    0.17,
                );
                let b = node(
                    m,
                    q + (across * 0.28 + axis * 0.065) * s,
                    n,
                    ink * 0.84,
                    BROAD,
                    sign,
                    0.21,
                    0.19,
                );
                let c = node(
                    m,
                    q + (across * 0.22 + axis * 0.34 - Y * 0.027) * s,
                    n,
                    ink,
                    BROAD,
                    sign * 0.93,
                    0.68,
                    0.26,
                );
                m.tri(hub, a, b);
                m.quad(hub, b, c, center);
                m.tri(center, c, end);
            }
        }
    });
}

fn sapling(m: &mut Mesh, p: Vec3, h: f32, tint: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        match g.below(11) {
            0 | 1 => return fan_palm(m, p, h, tint, g),
            2..=5 => return elephant_ear(m, p, h, g),
            _ => {}
        }
        let phase = g.f32() * TAU;
        for i in 0..9 {
            let t = i as f32 / 9.;
            let d = ray(phase + GOLD * i as f32);
            let s = h * g.range(0.75, 1.21);
            let delta = (d * (0.95 - t * 0.59) + Y * (0.07 + t)) * s;
            let ink = rgb(0x134136).lerp(tint, 0.26 + 0.69 * t);
            lamina(
                m,
                p,
                delta,
                d.cross(Y) * s * 0.17,
                s * 0.26,
                ink,
                BROAD,
                0.39,
            );
        }
        if g.chance(0.56) {
            let (tip, root) = [
                (0xffad23, 0xbd0c22),
                (0xffcdad, 0xed3e67),
                (0xedda75, 0xb44822),
                (0xe6e4dc, 0xc98db7),
            ][g.below(4)];
            let stem = p + Y * h * g.range(1.04, 1.3) + ray(phase) * 0.21 * h;
            ribbon(
                m,
                p,
                stem,
                ray(phase + FRAC_PI_2) * h * 0.024,
                Vec3::ZERO,
                tint,
                0.14,
            );
            for i in 0..6 {
                let a = i as f32 / 6.;
                let q = stem.lerp(p, 0.33 * a);
                let d = ray(phase + i as f32 * PI + a * 0.55);
                let color = rgb(tip).lerp(rgb(root), a);
                lamina(
                    m,
                    q,
                    (d * (0.16 + a * 0.16) + Y * 0.22) * h,
                    d.cross(Y) * h * 0.057,
                    -h * 0.064,
                    color,
                    PETAL,
                    0.16,
                );
            }
        }
    });
}

fn tussock(m: &mut Mesh, p: Vec3, h: f32, tint: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x54555353);
        let phase = TAU * g.f32();
        let blades = 7 + g.below(4);
        for k in 0..blades {
            let a = phase + k as f32 * GOLD;
            let d = ray(a);
            let t = k as f32 / blades as f32;
            let size = h * g.range(0.76, 1.13);
            let foot = p + d * (0.27 - 0.23 * t) * h;
            let reach = (d * (1. - t) * [0.73, 1., 1.21][form] + Y * (0.19 + t)) * size;
            let ink = tint * g.range(0.65, 1.26);
            ribbon(
                m,
                foot,
                foot + reach,
                d.cross(Y) * h * g.range(0.012, 0.036) * [0.82, 1., 1.19][form],
                Y * h * ([0.19, 0.27, 0.41][form] - 0.13 * t),
                ink,
                0.37,
            );
        }
        if h > 0.37 && g.chance(0.33) {
            let direction = ray(phase);
            let top = p + (Y * 1.73 + direction * 0.42) * h;
            let side = direction.cross(Y);
            let color = rgb(0xe1cf82);
            ribbon(m, p, top, side * 0.016 * h, Vec3::ZERO, tint, 0.11);
            for k in 0..5 {
                let a = k as f32 * 0.036;
                let d = ray(phase + GOLD * k as f32);
                lamina(
                    m,
                    top.lerp(p, a),
                    (d * 0.046 + Y * 0.15) * h,
                    d.cross(Y) * h * 0.019,
                    h * 0.014,
                    color,
                    NEEDLE,
                    0.16,
                );
            }
        }
    });
}

fn spike(m: &mut Mesh, p: Vec3, h: f32, tint: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x5350494b);
        let a = TAU * g.f32();
        let d = ray(a);
        let stem = Y * h + d * h * [0.033, 0.21, 0.49][form];
        let leaf = rgb(0x64a345);
        ribbon(
            m,
            p,
            p + stem,
            d.cross(Y) * h * 0.023,
            Vec3::ZERO,
            leaf,
            0.08,
        );
        for k in 0..10 {
            let t = k as f32 / 10.;
            let axial = ray(a + GOLD * k as f32);
            let s = if k < 3 {
                h * 0.33
            } else {
                h * ([0.168, 0.24, 0.31][form] - t * 0.11)
            };
            let color = if k < 3 {
                leaf
            } else {
                tint.lerp(rgb(0xffecd9), t * 0.53)
            };
            let pos = p + stem
                * (if k < 3 {
                    0.21 + 0.64 * t
                } else {
                    0.44 + t * 0.58
                });
            lamina(
                m,
                pos,
                (axial + Y * 0.68) * s,
                axial.cross(Y) * 0.48 * s,
                s * 0.15,
                color,
                if k < 3 { BROAD } else { PETAL },
                0.13,
            );
        }
    });
}

fn herb(m: &mut Mesh, p: Vec3, h: f32, tint: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x48455242);
        let a = g.f32() * TAU;
        let d = ray(a);
        let tip = p + (Y + d * [0.11, 0.28, 0.43][form]) * h;
        let blade = rgb(0x699e35);
        pedicel(m, p, tip, h * 0.014, blade, 0.10);
        for side in [-1., 1.] {
            let axis = d.cross(Y) * side;
            let at = p.lerp(tip, 0.39 + 0.11 * side);
            lamina(
                m,
                at,
                (axis * [0.28, 0.38, 0.51][form] + Y * 0.26) * h,
                d * h * [0.137, 0.091, 0.066][form],
                h * 0.092,
                blade,
                NEEDLE,
                0.14,
            );
        }
        flower(m, tip, h * g.range(0.108, 0.21), tint, a);
    });
}

// Avoid crowns on walls, brush on lintels and spreading surface roots
// suspended off a cliff. bed_contact also covers the exposed top of a cave.
fn ground(q: Vec3, min_y: f32) -> Option<(Vec3, Vec3)> {
    let (p, n) = terrain::bed_contact(q.x, q.z);
    if n.y < 0.60
        || p.y < min_y
        // Coastal stands use their own roots on dry ground. Do not let
        // inland canopies, flowers or litter fill the beach from behind.
        || (p.y < 4.61 && crate::island::littoral::sample(p,n.y).is_some())
        || p.y > terrain::height(q.x, q.z) + 0.12
        || crate::island::temples::reserved(p)
        || crate::island::garrison::sites::street(p)
    {
        return None;
    }
    Some((p, n))
}
// Canopy roots need more inland ground than a single tuft. The nearby
// sample catches a crown on a small rock within an otherwise sandy beach.
fn tree_habitat(p: Vec3, kind: crate::island::upland::Kind) -> bool {
    use crate::island::upland::Kind::*;
    if world::active().generator < 11 || p.y > 6.6 {
        return true;
    }
    let shore_tree = matches!(kind, PalmBay | SaltScrub | Dunes);
    let lowest = if shore_tree {
        1.36
    } else if matches!(kind, PineRidge | AlpineMeadow | Crags) {
        4.6
    } else {
        2.82
    };
    if p.y < lowest {
        return false;
    }
    let roots = if shore_tree { 0.62 } else { 1.8 };
    let survey = terrain::littoral();
    let mut inland = 0;
    for d in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
        let sample = p + d * roots;
        let bed = sample.with_y(terrain::height(sample.x, sample.z));
        if bed.y > lowest * 0.78 && !survey.sample(bed, 1.).is_some_and(|s| s.blend > 0.30) {
            inland += 1
        }
    }
    inland >= 3
}
fn pass_key(m: atoll::Island, tag: u64, i: u64) -> u64 {
    world::key(m.seed, tag, m.id as i32, 0, i)
}
fn trees(m: &mut Mesh, isle: atoll::Island) {
    use Species::*;
    let begin = m.vtx.len();
    let sign = super::super::upland::sign(isle);
    let mut stems = Vec::<(Vec3, f32)>::new();
    for i in 0..3600 {
        if m.vtx.len() - begin >= CANOPY_VERTS - 6800 {
            break;
        }
        let mut g = Rng::new(pass_key(isle, CROWN, i));
        // Interleave windward pioneers, moist valley adults and the open
        // rim. Each mother tree has a permanent random address.
        let a = TAU * g.f32();
        let (u, v) = match i % 11 {
            0 | 1 => {
                let r = g.f32().sqrt() * 14.;
                (-30. + a.cos() * r, -sign * 28. + a.sin() * r)
            }
            2 => {
                let r = isle.bowl + g.range(3., 9.);
                (r * a.cos(), r * a.sin())
            }
            _ => {
                let r = (isle.bowl.powi(2) + g.f32() * (69f32.powi(2) - isle.bowl.powi(2))).sqrt();
                (r * a.cos(), r * a.sin())
            }
        };
        if reserve(isle, u, v)
            || (u + 29.).abs() < 9.8 && (v - sign * 28.).abs() < 8.4
            || (u - 32.).abs() < 4.5 && (v.abs() - 41.).abs() < 6.6
        {
            continue;
        }
        let site = sample(isle, u, v);
        let Some((p, n)) = ground(isle.point(u, v, 0.), 0.75) else {
            continue;
        };
        if n.y < 0.71 || site.trail > 0.05 {
            continue;
        }
        let group = vnoise2(u * 0.125, v * 0.125, world::mix(isle.seed) as u32);
        let likelihood = match site.habitat {
            Habitat::Meadow => 0.01,
            Habitat::Rainforest => 0.99,
            Habitat::FernGully => 0.55,
            Habitat::Strand => 0.48,
            Habitat::Grove => 0.53,
            Habitat::Karst => 0.09,
            Habitat::Orchard => 0.46,
            Habitat::Heath => 0.054,
        };
        if !g.chance(likelihood * (0.43 + group * 1.08)) {
            continue;
        }
        let kind = match site.habitat {
            Habitat::Rainforest => [Fig, Fig, Fern, RainTree, RainTree][g.below(5)],
            Habitat::FernGully => {
                if g.chance(0.68) {
                    Fern
                } else {
                    Fig
                }
            }
            Habitat::Orchard => {
                if g.chance(0.71) {
                    OrchidTree
                } else {
                    RainTree
                }
            }
            Habitat::Grove => {
                if g.chance(0.62) {
                    Palm
                } else {
                    RainTree
                }
            }
            Habitat::Strand => Palm,
            Habitat::Heath | Habitat::Meadow => OrchidTree,
            Habitat::Karst => Fern,
        };
        let (h, space) = match kind {
            Fig => (g.range(11.6, 17.8), 2.43),
            RainTree => (g.range(8.1, 13.2), 2.04),
            Palm => (g.range(6.2, 12.7), 1.62),
            Fern => (g.range(2.8, 5.5), 1.22),
            OrchidTree => (g.range(5.9, 9.85), 1.93),
        };
        if stems
            .iter()
            .any(|&(q, r)| (p - q).with_y(0.).length_squared() < (space + r).powi(2))
        {
            continue;
        }
        if ecology::reserved(p + Y * h * 0.37, h * 0.53) {
            continue;
        }
        let start = m.vtx.len();
        let blocks = m.blocks.len();
        tree(m, p, n, h, kind, &mut g);
        if m.vtx.len() > start {
            m.tree_record(pass_key(isle, CROWN, i), start, blocks, p, h, "Tree", None);
            stems.push((p, space))
        }
    }
}

// Petal hues and flowering time are inherited over a patch. The colours
// change over several metres, with occasional outliers beside a parent.
fn flower_ink(m: atoll::Island, u: f32, v: f32) -> Vec3 {
    let salt = world::mix(m.seed ^ 0x524f5345 ^ m.id as u64) as u32;
    let band = (vnoise2((u + 0.46 * v) * 0.14, (v - 0.46 * u) * 0.14, salt) * 5.9).floor() as usize;
    rgb([0xf35341, 0xffac1b, 0xffe568, 0xffeee4, 0xca84ff, 0xf64a84][(band + salt as usize) % 6])
        * 1.29
}

fn patch(m: &mut Mesh, isle: atoll::Island, start: usize, index: u64) {
    let mut g = Rng::new(pass_key(isle, GROUND, index));
    let sign = super::super::upland::sign(isle);
    let a = TAU * g.f32();
    let d = g.f32().sqrt();
    let (u, v) = match index % 12 {
        0 | 1 => (-15. + a.cos() * d * 14., sign * 46. + a.sin() * d * 12.),
        2 | 3 => (-30. + a.cos() * d * 16., -sign * 28. + a.sin() * d * 16.),
        4 | 5 | 6 => {
            // The edge of each footpath has its own halo of low growth.
            let line = super::super::upland::trail(isle, g.below(6));
            let k = g.below(7);
            let q = line[k].lerp(line[k + 1], g.f32()) + ray(a) * (1.3 + d * 2.4);
            (q.x, q.z)
        }
        _ => {
            let r = (isle.bowl.powi(2) + d * d * (69f32.powi(2) - isle.bowl.powi(2))).sqrt();
            (r * a.cos(), r * a.sin())
        }
    };
    let env = sample(isle, u, v);
    let moisture = env.moisture;
    let shade = env.forest;
    let center = isle.point(u, v, 0.);
    let Some((p, _)) = ground(center, 0.43) else {
        return;
    };
    let wet = matches!(env.habitat, Habitat::FernGully | Habitat::Rainforest);
    let meadow = matches!(env.habitat, Habitat::Meadow);
    let heath = matches!(env.habitat, Habitat::Heath | Habitat::Karst);
    let wind = matches!(env.habitat, Habitat::Strand);
    let blooms = if meadow {
        env.flower.min(0.67)
    } else {
        env.flower * 0.57
    };
    let patch = vnoise2(
        (u + 0.71 * v) * 0.33,
        (v - 0.71 * u) * 0.22,
        (isle.seed >> 12) as u32 ^ 0x5508,
    );
    if !g.chance(0.39 + 0.91 * patch) {
        return;
    }
    let light = 0.7 + 0.37 * env.light;
    let color = if wind {
        rgb(0xb0b743)
    } else if heath {
        rgb(0x819244)
    } else if wet {
        rgb(0x447d38)
    } else {
        rgb(0x8fbc39)
    };
    let tint = color.lerp(rgb(0x398652), moisture * 0.49) * light;
    let petals = flower_ink(isle, u, v);
    for k in 0..(if meadow { 8 } else { 6 }) {
        if m.vtx.len() - start >= PATCH_VERTS - 1300 {
            return;
        }
        let disp = if k == 0 { 0. } else { g.range(0.21, 1.67) };
        let q = p + ray(g.f32() * TAU) * disp;
        let (x, z) = isle.local(q);
        if x.abs() < 1.4 || (x.abs() < 2.6 && z > 12. && z < 27.) {
            continue;
        }
        let Some((q, n)) = ground(q, 0.38) else {
            continue;
        };
        if (q.y - p.y).abs() > 1.74 {
            continue;
        }
        let foot = q - Y * 0.047;
        let thicket = (0.69 + patch * 0.76) * g.range(0.71, 1.29);
        let lane = sample(isle, x, z).trail;
        let size = thicket * (1. - 0.78 * lane);
        if lane > 0.52 {
            if g.chance(0.56) {
                continue;
            }
            tussock(m, foot, 0.19 * size, tint, &mut g);
        } else if k == 0 && wet && g.chance(0.42) && n.y > 0.71 {
            fern(m, foot, size * g.range(0.66, 1.37), false, &mut g);
        } else if k < 2 && g.chance(0.17 + shade * 0.46) && !meadow {
            sapling(m, foot, size * g.range(0.41, 1.27), tint * 1.26, &mut g);
        } else if k > 1
            && g.chance(
                blooms * (0.18 + patch * 0.7) * crate::island::bloom_patch(q, n.y, isle.seed),
            )
            && q.y > 0.82
        {
            let ink = if g.chance(0.87) {
                petals
            } else {
                flower_ink(isle, x + 2.64, z + 0.55)
            };
            if heath || g.chance(0.27) {
                spike(m, foot, g.range(0.35, 0.95) * size, ink, &mut g);
            } else {
                herb(m, foot, g.range(0.39, 0.76) * size, ink, &mut g);
            }
        } else {
            let length = if meadow {
                0.39
            } else if wind {
                0.31
            } else {
                0.45
            };
            tussock(m, foot, size * length, tint, &mut g);
        }
    }
}

fn islands(m: &mut Mesh, spec: world::Spec) {
    let first = m.vtx.len();
    for i in 0..6200 {
        if m.vtx.len() - first > 49000 {
            break;
        }
        let mut g = Rng::new(world::key(spec.seed, 0x53414c54574554, 0, 0, i));
        let p = vec3(g.sym() * 191., 0., g.sym() * 178.);
        if atoll::near(spec.seed, p.x, p.z).is_some() {
            continue;
        }
        let Some((q, n)) = ground(p, 0.82) else {
            continue;
        };
        if n.y < 0.69 {
            continue;
        }
        let salt = spec.seed as u32 ^ 0xa163;
        let wet = vnoise2(p.x / 13., p.z / 15., salt);
        if !g.chance(wet * 0.85) {
            continue;
        }
        for k in 0..4 {
            let p = q + ray(g.f32() * TAU) * g.range(0., 1.12);
            let Some((q, normal)) = ground(p, 0.81) else {
                continue;
            };
            let foot = q - Y * 0.051;
            let shade = rgb(0xc6bf47).lerp(rgb(0x39833c), wet);
            if k == 0 && wet > 0.62 {
                sapling(m, foot, g.range(0.52, 1.31), shade, &mut g);
            } else if k == 1
                && wet < 0.44
                && crate::island::bloom_patch(q, normal.y, spec.seed) > 0.45
            {
                spike(m, foot, g.range(0.36, 0.91), rgb(0xff9950), &mut g);
            } else {
                tussock(m, foot, g.range(0.25, 0.48), shade, &mut g);
            }
        }
    }
}

pub(super) fn generate(m: &mut Mesh, spec: world::Spec) {
    grotto::populate(m, spec);
    for isle in atoll::islands_for(spec.seed, spec.generator) {
        litter::populate(m, isle);
        if spec.generator >= 8 {
            stands::canopy(m, isle);
            if spec.generator>=11 {province_plants::populate(m,isle);}
            understory::populate(m, isle);
            if spec.generator >= 9 {
                banks::populate(m, isle);
            }
            if spec.generator >= 10 {
                canopy::sward(m, isle);
            }
            continue;
        }
        trees(m, isle);
        let start = m.vtx.len();
        for i in 0..3200 {
            if m.vtx.len() - start > PATCH_VERTS - 1300 {
                break;
            }
            patch(m, isle, start, i);
        }
    }
    islands(m, spec);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Build a small, terrain-independent transect. The vertex tags are also
    // the contract used by clearance::build to decide what can be walked through.
    fn transect(seed: u64) -> Mesh {
        let mut g = Rng::new(seed);
        let mut m = Mesh::default();
        let origin = Vec3::ZERO;
        let green = rgb(0x98af57);
        let gold = rgb(0xffad44);
        tussock(&mut m, origin, 0.6, green, &mut g);
        fern(&mut m, origin, 1.1, false, &mut g);
        sapling(&mut m, origin, 1.3, green, &mut g);
        fan_palm(&mut m, origin, 1.26, green, &mut g);
        elephant_ear(&mut m, origin, 0.8, &mut g);
        spike(&mut m, origin, 0.8, gold, &mut g);
        herb(&mut m, origin, 0.5, gold, &mut g);
        assert!(m.blocks.is_empty());
        assert!(m.vtx.iter().all(|v| v.mat == LEAF && v.motion[3] == -7.));
        for (i, kind) in [Species::Fern, Species::OrchidTree, Species::RainTree]
            .into_iter()
            .enumerate()
        {
            let start = m.vtx.len();
            let root = vec3(7. * (i + 1) as f32, 0., 0.);
            tree(&mut m, root, Y, 4. + 3. * i as f32, kind, &mut g);
            assert!(m.blocks.iter().any(|(p, r)| p.distance(root) < r + 0.1));
            assert!((1..6800).contains(&(m.vtx.len() - start)));
        }
        m
    }

    #[test]
    fn plants_have_finite_geometry_stable_addresses_and_distinct_wind_tags() {
        for seed in [151, 18271, 710319] {
            let m = transect(seed);
            let copy = transect(seed);
            assert_eq!(m.idx, copy.idx);
            assert_eq!(m.blocks, copy.blocks);
            assert_eq!(m.vtx.len(), copy.vtx.len());
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            for (v, other) in m.vtx.iter().zip(&copy.vtx) {
                assert_eq!(v.p, other.p);
                assert!(Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized());
                assert!(Vec3::from(v.col).is_finite());
                if v.mat == BARK {
                    assert_eq!(v.motion[3], -8.);
                } else {
                    let [x, t, style, tag] = v.motion;
                    assert_eq!((v.mat, tag), (LEAF, -7.));
                    assert!((-1.0..=1.0).contains(&x) && (0.0..=1.0).contains(&t));
                    assert!([BROAD, NEEDLE, PETAL, 4., canopy::FERN].contains(&style.round()));
                }
            }
        }
    }
}
