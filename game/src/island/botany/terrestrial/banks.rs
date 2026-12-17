//! Directed plantings follow the prevailing wind, rock fractures and slope
//! contours. A stand's bloom palette, growth form and age gradient persist
//! across its lobes. Independent streams prevent rerolling adjacent stands.
use super::*;
use crate::island::upland::{self, Kind};
use Kind::*;

const DRIFTS: u64 = 0x45564f4355464645;
const PATCH_BUDGET: usize = 473_000;
const WAX: f32 = 4.;
const AWN: f32 = 6.;

// A folded blade with a curved midrib and variable width. Torn margins
// part along a side vein. Both sides still meet at the same rib.
fn sail(m: &mut Mesh, p: Vec3, d: Vec3, w: Vec3, bend: Vec3, ink: Vec3, tears: usize, g: &mut Rng) {
    let broad = w.length();
    let side = w.normalize_or_zero();
    let flutter = g.range(0.02, 0.13);
    let flex = g.range(0.21, 0.37);
    let count = if tears > 0 { 10 } else { 6 };
    let path = |t: f32| p + d * t + bend * (4. * t * (1. - t));
    let mut last = [0; 3];
    for i in 0..=count {
        let t = i as f32 / count as f32;
        let apex = path(t);
        let tangent = (path(t + 0.01) - path(t - 0.01)).normalize_or_zero();
        let mut n = tangent.cross(side).normalize_or_zero();
        if n.y < 0. {
            n = -n;
        }
        let width = if i == 0 {
            0.016
        } else if i == count {
            0.021
        } else {
            (0.99 - 0.17 * t) * (t * PI).sin().powf(0.62)
        };
        let color = ink * (0.52 + 0.51 * t.sqrt());
        let wave = t * flex;
        let centre = node(m, apex, n, color * 1.08, WAX, 0., t, wave);
        let mut next = [centre; 3];
        for (j, sign) in [-1., 1.].into_iter().enumerate() {
            let across = side * sign;
            let v = apex
                + width * broad * (across - n * (0.17 + flutter * (t * 11. + 1.4 * sign).cos()));
            let tilt = (n + across * (0.41 + flutter * (t * 11.).sin())).normalize_or_zero();
            let rim = node(m, v, tilt, color * g.range(0.72, 0.94), WAX, sign, t, wave);
            next[j + 1] = rim;
            if i == 0 {
                continue;
            }
            if tears > 0 && i > 2 && i < count && g.below(10) < tears {
                let a = node(
                    m,
                    apex + across * broad * 0.14 - d * 0.059,
                    n,
                    color * 0.81,
                    WAX,
                    sign * 0.15,
                    t - 0.06,
                    wave,
                );
                m.tri(last[0], last[j + 1], a);
                m.tri(a, centre, last[0]);
                m.tri(a, centre, rim);
            } else {
                m.quad(last[0], last[j + 1], rim, centre);
            }
        }
        last = next;
    }
}

fn heliconia(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, orchid: bool, g: &mut Rng) {
    let form = variety(p, 0x48454c49);
    // Short upright beaks, a long paired torch or a pendant spike.
    let raceme = Y * [0.22, 0.45, -0.39][form] + wind * [0.08, 0.12, 0.47][form];
    let phase = g.f32() * TAU;
    let main = ray(phase);
    let ink = rgb([0x156e4c, 0x307c38, 0x297746, 0x187463][g.below(4)]);
    for i in 0..7 {
        let y = i as f32 / 7.;
        let d = ray(phase + PI * i as f32 + g.sym() * 0.64);
        let side = d.cross(Y);
        let shaft = p + h * (Y * (0.21 + y * 0.48) + d * (0.35 - 0.31 * y));
        ribbon(
            m,
            p,
            shaft,
            side * h * 0.021,
            -main * h * 0.071,
            ink * 1.21,
            0.072,
        );
        let delta = (d * (0.82 - y * 0.61) + Y * (y - 0.21) + wind * 0.17) * h;
        let bend = Y * h * (0.30 - 0.24 * y) + d * h * 0.07;
        let color = ink.lerp(rgb(0xaee461), y * y * 0.81) * g.range(0.89, 1.24);
        sail(
            m,
            shaft,
            delta,
            side * h * g.range(0.105, 0.192) * [1.22, 0.78, 1.03][form],
            bend,
            color,
            if i < 5 { 2 } else { 0 },
            g,
        );
    }
    // Dorsal bracts have a yellow margin on a scarlet or magenta keel.
    let tippy = if orchid { rgb(0xffc6ff) } else { rgb(0xffcc43) };
    let core = if orchid { rgb(0xca2e83) } else { rgb(0xf13b1f) };
    let mid = p + h * (Y * [1.06, 1.04, 1.37][form] + main * 0.17);
    let side = main.cross(Y);
    ribbon(m, p, mid, side * 0.021 * h, Vec3::ZERO, ink, 0.069);
    for j in 0..7 {
        let t = j as f32 / 7.;
        let b = mid + h * raceme * t;
        let d = ray(phase + PI * j as f32 + 0.41 * t);
        let span = h * (0.25 - 0.13 * t);
        let end = d * span + Y * span * [1.12, 0.57, 0.32][form];
        let c = core.lerp(tippy, t * 0.55);
        ribbon(
            m,
            b,
            b + h * raceme / 7.,
            side * 0.014 * h,
            Vec3::ZERO,
            core,
            0.069,
        );
        for sign in [-1., 1.] {
            lamina(
                m,
                b,
                end + side * span * 0.11 * sign,
                (Y + side * 0.81 * sign) * span * 0.23,
                -span * 0.058,
                c,
                PETAL,
                0.106,
            );
        }
        lamina(
            m,
            b + end * 0.62,
            (d * 0.3 + Y * 0.39) * span,
            side * span * 0.13,
            span * 0.039,
            tippy,
            PETAL,
            0.122,
        );
    }
}

// Scoop-shaped corollas. Four flared paddles surround a darker base.
// The lip has a shallow notch and two curling lobes rather than a point.
fn poppy(m: &mut Mesh, p: Vec3, h: f32, ink: Vec3, wind: Vec3, g: &mut Rng) {
    let form = variety(p, 0x504f5059);
    let ink = ink.lerp(rgb([0xff4a2e, 0xffb44b, 0xffc5f1][form]), 0.31);
    let cup = [1.21, 0.92, 0.4][form];
    let phase = g.f32() * TAU;
    let top = p + h * (Y + wind * 0.23 + ray(phase) * 0.17);
    let leaf = rgb(0x6a963c);
    pedicel(m, p, top, h * 0.012, leaf, 0.074);
    for i in 0..3 {
        let d = ray(phase + GOLD * i as f32);
        lamina(
            m,
            p.lerp(top, 0.17 + 0.16 * i as f32),
            (d * 0.34 + Y * 0.21) * h,
            d.cross(Y) * h * 0.047,
            h * 0.074,
            leaf,
            NEEDLE,
            0.16,
        );
    }
    let neck = h * g.range(0.092, 0.161) * [1., 1.22, 1.39][form];
    let lean = wind * 0.17 + ray(phase) * 0.17;
    let axis = (Y + lean).normalize_or_zero();
    for j in 0..4 {
        let blade = ray(phase + FRAC_PI_2 * j as f32);
        let side = axis.cross(blade).normalize_or_zero();
        let d = side.cross(axis);
        let n = (axis - d * 0.61).normalize_or_zero();
        let c = ink * g.range(0.76, 1.16);
        let petiole = node(m, top, n, c * 0.67, PETAL, 0., 0., 0.074);
        let mut prev = (0, 0);
        for k in 0..=4 {
            let x = k as f32 * 0.5 - 1.;
            let a = top
                + neck
                    * (d * (0.55 - 0.14 * x * x)
                        + side * x * 0.47
                        + axis * cup * (0.29 + 0.17 * x * x));
            let b = top
                + neck
                    * (d * (1. - 0.56 * x * x)
                        + side * x * [0.71, 0.85, 0.96][form]
                        + axis * (0.91 * cup + 0.18 * x * x + 0.1 * (x * PI).sin().abs()));
            let nn = (n + side * x * 0.39).normalize_or_zero();
            let mid = node(m, a, nn, c * 0.88, PETAL, x, 0.46, 0.091);
            let tip = node(m, b, nn, c * 1.13, PETAL, x, 1., 0.117);
            if k > 0 {
                m.tri(petiole, prev.0, mid);
                m.quad(prev.0, prev.1, tip, mid);
            }
            prev = (mid, tip);
        }
        lamina(
            m,
            top,
            (axis * (0.67 * cup) + d * 0.22) * neck,
            side * 0.145 * neck,
            0.,
            rgb(0xffd246),
            PETAL,
            0.093,
        );
    }
}

// The flowering raceme opens at the base first, with a pale, tight tip.
fn lupine(m: &mut Mesh, p: Vec3, h: f32, ink: Vec3, wind: Vec3, g: &mut Rng) {
    let form = variety(p, 0x4c555049);
    let ink = ink.lerp(rgb([0x6e48ba, 0xf08db5, 0x698dfc][form]), 0.42);
    let phase = g.f32() * TAU;
    let direction = ray(phase);
    let leaf = rgb(0x629549);
    let axis = Y + wind * 0.14 + direction * 0.16;
    let stem = axis * h;
    let width = direction.cross(Y);
    ribbon(m, p, p + stem, width * 0.016 * h, Vec3::ZERO, leaf, 0.057);
    for j in 0..3 {
        let d = ray(phase + GOLD * j as f32);
        let a = p + stem * (0.079 + 0.112 * j as f32);
        let hub = a + h * (d * 0.17 + Y * 0.083);
        ribbon(m, a, hub, d.cross(Y) * 0.012 * h, Vec3::ZERO, leaf, 0.075);
        for k in 0..6 {
            let l = ray(phase + k as f32 * TAU / 6.);
            lamina(
                m,
                hub,
                (d * 0.047 + l * 0.145 + Y * 0.056) * h,
                l.cross(Y) * h * 0.037,
                h * 0.03,
                leaf,
                NEEDLE,
                0.093,
            );
        }
    }
    let apex = rgb([0xf7d598, 0xffeee5, 0xe0dfff][form]);
    for j in 0..20 {
        let t = j as f32 / 20.;
        let d = ray(phase + GOLD * j as f32);
        let stem = p + stem * (1. - [0.39, 0.53, 0.69][form] * (1. - t));
        let extent = h * ([0.153, 0.123, 0.105][form] - 0.069 * t);
        let side = d.cross(Y);
        let pigment = ink.lerp(apex, t * t * 0.78);
        lamina(
            m,
            stem,
            (d + Y * 0.42) * extent,
            side * extent * 0.53,
            extent * (-0.17),
            pigment,
            PETAL,
            0.078,
        );
        if j < 15 {
            lamina(
                m,
                stem,
                (d * 0.5 + Y * 0.57) * extent,
                side * extent * 0.29,
                extent * 0.13,
                apex,
                PETAL,
                0.079,
            );
        }
    }
}

// The stem bends as one piece, with the awns bound to its upper third.
// Fine stalks emerge together by the open side of a thicket.
fn plumes(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, tint: Vec3, dune: bool, g: &mut Rng) {
    let form = variety(p, 0x504c554d);
    let start = m.vtx.len();
    let phase = TAU * g.f32();
    let old = tint.lerp(rgb(0xdb9343), g.range(0.08, 0.51));
    let color = if dune {
        rgb(0xffe5a9)
    } else {
        old.lerp(rgb(0xffddd5), g.range(0.45, 0.85))
    };
    let num = if dune { 4 } else { 3 };
    for k in 0..num {
        let d = ray(phase + GOLD * k as f32);
        let height = g.range(0.61, 1.13) * h;
        let along = Y + wind * g.range(0.22, 0.57) + d * 0.26;
        let stem = |t: f32| p + height * (along * t - wind * 0.41 * t * (1. - t));
        let side = d.cross(Y);
        for j in 0..4 {
            let t = j as f32 * 0.25;
            ribbon(
                m,
                stem(t),
                stem(t + 0.25),
                side * height * 0.012,
                Vec3::ZERO,
                old,
                0.09,
            );
            if j > 1 {
                continue;
            }
            let begin = stem(t);
            let end = begin + (along * 0.62 + d * 0.37 - Y * 0.47) * height;
            ribbon(
                m,
                begin,
                end,
                side * height * 0.041,
                Y * height * 0.26,
                tint,
                0.28,
            );
        }
        let tilt = along + wind * [0.07, 0.36, 0.63][form];
        for j in 0..7 {
            let t = j as f32 / 7.;
            let a = stem(0.76 + t * 0.24);
            let r = ray(phase + j as f32 * GOLD);
            let span = height * ([0.19, 0.16, 0.133][form] - 0.09 * t);
            lamina(
                m,
                a,
                (r * [0.31, 0.57, 1.04][form] + tilt) * span,
                r.cross(Y) * span * [0.28, 0.19, 0.14][form],
                0.,
                color * (0.76 + 0.43 * t),
                NEEDLE,
                0.125,
            );
        }
    }
    // Carry the whole shaft on a common bend. Mid-segment vertices use
    // height in metres so wind does not separate growth joints.
    for v in &mut m.vtx[start..] {
        v.motion[2] = AWN;
        let t = ((v.p[1] - p.y) / h).clamp(0., 1.);
        v.aux = t * 0.43;
    }
}

// A compact coastal thicket. Waxed leaves form paired fans around orange
// fruit, blue-grey in salt spray and dark green at sheltered palm roots.
fn scrub(m: &mut Mesh, p: Vec3, h: f32, wind: Vec3, silver: bool, g: &mut Rng) {
    let form = variety(p, 0x53435242);
    let phase = TAU * g.f32();
    let base = if silver { rgb(0x568279) } else { rgb(0x397d40) };
    let light = if silver { rgb(0xb8cdb1) } else { rgb(0xacbd51) };
    for i in 0..5 {
        let axis = ray(phase + GOLD * i as f32);
        let blade = axis.cross(Y);
        let branch = (axis * [0.41, 0.61, 0.81][form]
            + Y * g.range(0.47, 1.)
            + wind * [0.12, 0.34, 0.48][form])
            * h;
        let end = p + branch;
        ribbon(m, p, end, blade * 0.028 * h, Vec3::ZERO, base * 0.74, 0.083);
        for j in 0..4 {
            let t = j as f32 * 0.21 + 0.34;
            let tip = p + branch * t;
            let tint = base.lerp(light, t * t * 0.69);
            for sign in [-1., 1.] {
                let delta = h * (blade * 0.22 * sign + axis * 0.14 + Y * (0.08 * t - 0.017));
                lamina(
                    m,
                    tip,
                    delta,
                    (axis + Y * 0.51) * h * [0.16, 0.12, 0.074][form],
                    h * 0.046,
                    tint,
                    WAX,
                    0.14,
                );
            }
        }
        if g.chance(0.41) {
            for j in 0..3 {
                let dir = ray(phase + GOLD * j as f32);
                let size = h * g.range(0.035, 0.061);
                let hub = end + size * dir;
                let color = rgb([0xff3e27, 0xec592e, 0xf49a38][g.below(3)])
                    .lerp(rgb([0xbc2653, 0xe75223, 0x643379][form]), 0.64);
                // Distinct lobes, no solid collision volume on a berry.
                let begin = m.vtx.len();
                pipe(m, 5, LEAF, 4, |t| {
                    (
                        hub + Y * (2. * t - 1.) * size,
                        size * (0.15 + 0.85 * (PI * t).sin()),
                        color,
                        0.08,
                    )
                });
                for v in &mut m.vtx[begin..] {
                    v.motion = [0., 0.65, PETAL, -7.];
                }
            }
        }
    }
}

// Aeonium rosettes open towards the free face of a fissure. Each
// generation of leaves overlaps the older copper-coloured layer below.
fn cabbage(m: &mut Mesh, p: Vec3, n: Vec3, h: f32, g: &mut Rng) {
    let form = variety(p, 0x43414247);
    let phase = TAU * g.f32();
    let core = rgb([0xaacb53, 0xc2d586, 0xc7da8b, 0x8dbf6c][g.below(4)]);
    let blush = rgb([0x823447, 0xbd572f, 0x764958, 0x738747][g.below(4)]);
    for k in 0..21 {
        let age = k as f32 / 21.;
        let side = n.cross(ray(phase + GOLD * k as f32)).normalize_or_zero();
        let d = side.cross(n);
        let len = h * g.range(0.84, 1.2) * (1. - 0.51 * age);
        let rim = p + n * age * h * [0.16, 0.34, 0.56][form];
        let out =
            (d * ([1.17, 1.02, 0.89][form] - age * 0.80) + n * (0.08 + age.powi(2) * 0.98)) * len;
        let ink = blush.lerp(core, ramp(-0.31, 0.69, age));
        sail(
            m,
            rim,
            out,
            side * len * [0.33, 0.29, 0.186][form],
            n * (-0.17 * len),
            ink,
            0,
            g,
        );
    }
}

fn iris(m: &mut Mesh, p: Vec3, h: f32, ink: Vec3, g: &mut Rng) {
    let form = variety(p, 0x49524953);
    let ink = ink.lerp(rgb([0x7858ba, 0xd75fbd, 0xffcc56][form]), 0.56);
    let phase = g.f32() * TAU;
    let stem = ray(phase);
    let tip = p + h * (Y + stem * 0.13);
    let tone = rgb(0x579344);
    ribbon(
        m,
        p,
        tip,
        stem.cross(Y) * h * 0.023,
        Vec3::ZERO,
        tone,
        0.041,
    );
    for j in 0..5 {
        let d = ray(phase + j as f32 * GOLD);
        lamina(
            m,
            p,
            (Y * 0.91 + d * 0.39) * h * g.range(0.57, 0.94),
            d.cross(Y) * h * 0.067,
            0.12 * h,
            tone,
            NEEDLE,
            0.18,
        );
    }
    for k in 0..3 {
        let d = ray(phase + k as f32 * TAU / 3.);
        let span = d.cross(Y);
        sail(
            m,
            tip,
            h * (d * [0.27, 0.35, 0.41][form] - Y * [0.22, 0.076, -0.063][form]),
            span * h * [0.092, 0.129, 0.152][form],
            Y * 0.14 * h,
            ink,
            0,
            g,
        );
        lamina(
            m,
            tip,
            (Y * 0.34 - d * 0.15) * h,
            span * h * 0.103,
            -0.012 * h,
            ink.lerp(rgb(0xffebcb), 0.51),
            PETAL,
            0.11,
        );
        lamina(
            m,
            tip,
            (Y * 0.052 + d * 0.23) * h,
            span * h * 0.051,
            0.11 * h,
            rgb(0xffc548),
            PETAL,
            0.097,
        );
    }
}

// Smooth heart-shaped lobes fold around the petiole. Side veins radiate
// from the junction, with the basal sinus curving behind on either side.
pub(super) fn shield(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x53484945);
        let phase = TAU * g.f32();
        let pigment = rgb([0x287762, 0x527c35, 0x4f3159, 0x658836, 0x246544][g.below(5)]);
        for j in 0..5 {
            let age = j as f32 * 0.2;
            let d = ray(phase + GOLD * j as f32 + 0.17 * g.sym());
            let side = d.cross(Y);
            let len = h * g.range(0.51, 0.89);
            let hinge = p + len * (d * (0.62 - 0.45 * age) + Y * (0.49 + 0.61 * age));
            let ink = pigment * (0.87 + 0.37 * age) * g.range(0.93, 1.17);
            ribbon(m, p, hinge, side * len * 0.019, -d * 0.069 * len, ink, 0.08);
            let shaft = d + Y * (age * 0.51 - 0.41);
            let normal = side.cross(shaft).normalize_or_zero();
            let tilt = g.sym() * 0.24;
            let hub = node(m, hinge, normal, ink * 1.36, WAX, 0., 0.07, 0.061);
            let mut old = [hub; 3];
            for k in 0..=18 {
                let a = TAU * k as f32 / 18.;
                let (s, c) = a.sin_cos();
                let lobes = 1. + [0., 0.059, 0.19][form] * (5. * a).cos();
                let shape = 0.23 + 0.39 * (1. + s).sqrt() * lobes;
                let z = shape * s + 0.08;
                let x = [0.51, 0.42, 0.34][form] * c * (1. - 0.52 * s) * lobes;
                let axis = shaft * z + side * x;
                let tip = axis + Y * (0.065 + tilt * x - 0.61 * z * z - 0.51 * x * x);
                let n = (normal + side * (x - tilt) + d * z * 0.88).normalize_or_zero();
                let mut row = [hub; 3];
                for i in 0..3 {
                    let f = (i + 1) as f32 / 3.;
                    let point = hinge + len * (axis.lerp(tip, f) * f + Y * (0.21 * f * (1. - f)));
                    let tint = ink * (1.12 - 0.17 * f + 0.042 * (3. * a).cos());
                    row[i] = node(
                        m,
                        point,
                        n,
                        tint,
                        WAX,
                        (x * f * 2.06).clamp(-1., 1.),
                        (z * f + 0.11).clamp(0., 1.),
                        0.066 + 0.18 * f,
                    );
                    if k > 0 {
                        if i == 0 {
                            m.tri(hub, row[0], old[0])
                        } else {
                            m.quad(old[i - 1], old[i], row[i], row[i - 1]);
                        }
                    }
                }
                old = row;
            }
        }
    });
}

// The full bed takes its scale from its centre plant. Downwind seedlings
// are shorter and more tightly packed. Species mix only on the outer lobe.
#[derive(Clone, Copy)]
struct Colony {
    kind: Kind,
    wind: Vec3,
    tint: Vec3,
    petals: Vec3,
    variant: usize,
}

impl Colony {
    fn new(isle: atoll::Island, kind: Kind, p: Vec3, g: &mut Rng) -> Self {
        let (u, v) = isle.local(p);
        let salt = world::mix(isle.seed ^ DRIFTS) as u32;
        let flow = ray(isle.phase + vnoise2(u * 0.061, v * 0.061, salt) * 1.7);
        let axis = ray(isle.phase * 0.43);
        let transverse = axis.cross(Y);
        let bend = vnoise2(u * 0.053, v * 0.11, salt ^ 24) * 2.;
        let band = vnoise2(
            p.dot(axis) * 0.072,
            p.dot(transverse) * 0.26 + bend,
            salt ^ 33,
        );
        let palette = match kind {
            Grassland | Wildflowers | Savanna => {
                [0xff8123, 0xffaf0e, 0xffc526, 0xed6725, 0xababfb, 0x9872f8]
            }
            PineRidge | Crags | AlpineMeadow => {
                [0xf1e9ff, 0xb893fd, 0x5553b9, 0x8260f3, 0xf05b91, 0xfff2ae]
            }
            Limestone | Sinkhole | CliffGarden => {
                [0xdda2ff, 0xffdaa2, 0xe95886, 0xa596ff, 0xffd927, 0xfafaff]
            }
            SaltScrub | Dunes | PalmBay => {
                [0xe26f32, 0xf2ccbe, 0xf9e1f5, 0xff9156, 0xffa4eb, 0xecc182]
            }
            _ => [0xe6426b, 0xe04448, 0xb649a7, 0xe88554, 0xffb429, 0xda84f7],
        };
        let ink = palette[((band * 6.) as usize).min(5)];
        let petals = rgb(ink) * 0.99;
        let tint = understory::color(kind) * (0.74 + vnoise2(u * 0.137, v * 0.137, salt) * 0.56);
        Self {
            kind,
            wind: flow,
            tint,
            petals,
            variant: g.below(4),
        }
    }
    fn grow(&self, m: &mut Mesh, p: Vec3, n: Vec3, h: f32, k: usize, g: &mut Rng) {
        m.grow_at(p, |m| {
            let Self {
                kind,
                wind,
                tint,
                petals,
                variant,
            } = *self;
            let main = k == 0;
            let companion = k < 3 && !main;
            let profuse = variant > 1;
            let young = tint.lerp(rgb(0x95be49), 0.26) * g.range(0.81, 1.21);
            let stone = || n.lerp(Y, 0.19).normalize_or_zero();
            match kind {
                CloudForest | FernGully | OrchidWood => {
                    if main {
                        match kind {
                            FernGully if variant != 3 => canopy::brake(m, p, h * 1.54, false, g),
                            CloudForest if variant == 0 => shield(m, p, h * 1.44, g),
                            _ => heliconia(m, p, h, wind, kind == OrchidWood, g),
                        }
                    } else if companion {
                        if kind == FernGully && k == 1 {
                            shield(m, p, h, g)
                        } else if profuse {
                            understory::bromeliad(m, p, 0.63 * h, g)
                        } else {
                            sapling(m, p, 0.79 * h, young, g)
                        }
                    } else if kind == OrchidWood && g.chance(0.62) {
                        iris(m, p, h * 0.63, petals, g);
                    } else if g.chance(0.41) {
                        understory::bromeliad(m, p, 0.46 * h, g)
                    } else {
                        tussock(m, p, h * 0.62, young, g)
                    }
                }
                Grassland | Dunes | Savanna => {
                    let dune = kind == Dunes;
                    let height = h * if dune { 0.57 } else { 0.92 };
                    if main || companion && profuse {
                        plumes(m, p, height, wind, tint, dune, g);
                    } else if companion && kind == Savanna && variant == 0 {
                        scrub(m, p, h * 0.71, wind, true, g)
                    } else if g.chance(if kind == Grassland { 0.17 } else { 0.064 }) {
                        poppy(m, p, 0.69 * h, petals, wind, g)
                    } else {
                        understory::rye(m, p, height * 0.69, wind, tint, g.chance(0.22), g)
                    }
                }
                Wildflowers => {
                    if main && variant == 3 || companion && variant == 2 {
                        lupine(m, p, 0.74 * h, rgb(0x7860eb), wind, g)
                    } else if g.chance(0.82) {
                        poppy(m, p, 0.60 * h, petals, wind, g)
                    } else {
                        understory::rye(m, p, 0.57 * h, wind, tint, false, g)
                    }
                }
                PineRidge | AlpineMeadow | Crags => {
                    if kind == Crags && (main || companion && profuse) {
                        cabbage(m, p, stone(), 0.19 * h, g)
                    } else if main || kind == AlpineMeadow && g.chance(0.39) {
                        lupine(m, p, 0.83 * h, petals, wind, g);
                    } else if k < 5 && kind == PineRidge && variant == 1 {
                        scrub(m, p, h * 0.49, wind, true, g)
                    } else if g.chance(0.54) {
                        poppy(
                            m,
                            p,
                            h * 0.47,
                            if profuse { rgb(0xffecd3) } else { petals },
                            wind,
                            g,
                        );
                    } else {
                        understory::rye(m, p, h * 0.38, wind, tint, false, g)
                    }
                }
                PalmBay | SaltScrub => {
                    if main && kind == PalmBay {
                        fan_palm(m, p, h * 0.93, tint, g)
                    } else if main || companion && profuse {
                        scrub(m, p, h * 0.8, wind, kind == SaltScrub, g)
                    } else if k < 5 && g.chance(0.34) {
                        iris(m, p, 0.6 * h, petals, g)
                    } else {
                        understory::rye(m, p, h * 0.54, wind, young, false, g)
                    }
                }
                Sinkhole | CliffGarden | Limestone => {
                    if kind == Sinkhole && main {
                        heliconia(m, p, h * 0.94, wind, false, g)
                    } else if main && kind == Limestone {
                        iris(m, p, h * 0.93, petals, g)
                    } else if main || (companion && kind == CliffGarden) {
                        cabbage(m, p, stone(), 0.39 * h, g)
                    } else if kind == Sinkhole && companion {
                        shield(m, p, h * 0.93, g)
                    } else if g.chance(0.41) {
                        herb(m, p, h * 0.46, petals, g)
                    } else {
                        understory::rosette(
                            m,
                            p,
                            h * 0.27,
                            stone(),
                            tint,
                            petals,
                            g.chance(0.28),
                            g,
                        )
                    }
                }
            }
        });
    }
}

// Test the whole flower spike against the trunk, including the lean of
// an older tree. Ground contact alone misses the bend at eye height.
fn trunk_in_way(m: &Mesh, foot: Vec3, height: f32) -> bool {
    let top = foot.y + 1.48 * height;
    m.blocks.iter().any(|(centre, r)| {
        if centre.y + r < foot.y || centre.y - r > top {
            return false;
        }
        let reach = (centre.y - foot.y).clamp(0., height) * 0.25 + height * 0.22;
        (foot - *centre).with_y(0.).length_squared() < (r + reach).powi(2)
    })
}

fn plant(m: &mut Mesh, isle: atoll::Island, p: Vec3, n: Vec3, kind: Kind, g: &mut Rng) {
    let stand = Colony::new(isle, kind, p, g);
    let woodland = matches!(kind, CloudForest | FernGully | OrchidWood | Sinkhole)
        && world::active().generator >= 11;
    let plains = matches!(
        kind,
        Grassland | Wildflowers | Savanna | Dunes | AlpineMeadow
    );
    let height = g.range(0.89, 1.43);
    let count = if plains {
        13 + g.below(20)
    } else {
        6 + g.below(8)
    };
    let extent = if plains {
        g.range(2.4, 5.4)
    } else {
        g.range(1.13, 2.88)
    };
    let aspect = if plains {
        g.range(0.16, 0.38)
    } else {
        g.range(0.29, 0.64)
    };
    let fold = g.sym() * 0.29;
    let across = if n.y < 0.89 {
        n.cross(Y).normalize_or_zero()
    } else if plains {
        stand.wind
    } else {
        ray(g.f32() * TAU)
    };
    let normal = across.cross(Y);
    let knot = g.range(0.47, 0.93);
    for k in 0..count {
        let young = k as f32 / count as f32;
        let along = if k == 0 {
            0.
        } else if k < 3 {
            g.range(0.15, 0.36) * if k == 1 { 1. } else { -1. }
        } else if k < 5 {
            knot + g.sym() * 0.13
        } else {
            g.sym()
        };
        let cross = if k == 0 {
            0.
        } else {
            aspect * g.sym() * (1. - along.abs() * 0.43) + along * along * fold
        };
        let q = p + (across * along + normal * cross) * extent;
        let (x, z) = isle.local(q);
        if x.abs() < 1.62 || x.abs() < 3.4 && (z.abs() - 23.).abs() < 6.4 {
            continue;
        }
        let Some((q, n)) = ground(q, 0.39) else {
            continue;
        };
        if (p.y - q.y).abs() > 1.53 || crate::island::bloom_patch(q, n.y, isle.seed) < 0.20 {
            continue;
        }
        let lane = sample(isle, x, z).trail;
        if lane > 0.43 {
            continue;
        }
        let mut scale = height * (1. - 0.39 * young) * g.range(0.83, 1.16) * (1. - lane);
        if along.abs() > 0.82 || cross.abs() > 0.46 {
            scale *= 0.73;
        }
        let foot = q - Y * 0.033;
        if lane > 0.17 {
            understory::rye(m, foot, scale * 0.28, stand.wind, stand.tint, false, g);
        } else {
            if reserve(isle, x, z) {
                scale = scale.min(0.69);
            }
            if woodland && k < 3 && trunk_in_way(m, foot, scale) {
                continue;
            }
            stand.grow(m, foot, n, scale, k, g);
        }
    }
}

// A vertical cliff often occupies less than one horizontal ground sample.
// Draw its plant sites directly from seams of exposed mesh triangles.
// Rock outside the sunlit crown carries long, thin strings of sedum.
fn seam(m: &mut Mesh, p: Vec3, n: Vec3, high: bool, g: &mut Rng) {
    m.grow_at(p, |m| {
        let side = n.cross(Y).normalize_or_zero();
        let up = side.cross(n).normalize_or_zero();
        let h = if high {
            g.range(0.35, 0.85)
        } else {
            g.range(0.68, 1.56)
        };
        let width = h * g.range(0.64, 1.19);
        let length = g.range(0.94, 2.65).min((p.y - 0.84) / h);
        let tint = if high { rgb(0x76853e) } else { rgb(0x357640) };
        let sun = rgb(0xb5c44c);
        let red = if high { rgb(0xa793ef) } else { rgb(0xee7732) };
        let root = p - n * 0.039;
        for _ in 0..if high { 2 } else { 4 } {
            let across = g.sym();
            let first = root + (n * 0.23 + Y * 0.16) * h + side * across * width * 0.35;
            let stretch = length * h * (1. - 0.56 * across.abs());
            let point = |t: f32| {
                let reach = n * (t * 0.16 + h * 0.17) + side * across * width * 0.64;
                first + reach * t + Y * stretch * (0.08 * t - 1.06 * t * t)
            };
            ribbon(m, root, first, side * 0.051 * h, Vec3::ZERO, tint, 0.01);
            let shade = tint.lerp(sun, g.f32() * 0.36);
            for j in 0..6 {
                let t = j as f32 / 6.;
                let a = point(t);
                let b = point((j + 1) as f32 / 6.);
                let pigment = shade * (0.71 + 0.41 * t);
                ribbon(m, a, b, side * 0.022 * h, Vec3::ZERO, pigment, 0.071);
                for sign in [-1., 1.] {
                    let joint = a.lerp(b, 0.5 + sign * 0.22);
                    let reach = h * g.range(0.19, 0.36) * (1. - t * 0.56);
                    let dir = side * sign + n * 0.41 + Y * (0.58 - t);
                    lamina(
                        m,
                        joint,
                        dir * reach,
                        (up + n * 0.41) * reach * 0.59,
                        reach * 0.21,
                        pigment,
                        BROAD,
                        0.19,
                    );
                }
            }
        }
        let spray = root + n * 0.19 * h;
        ribbon(m, root, spray, side * 0.055 * h, Vec3::ZERO, tint, 0.012);
        for i in 0..13 {
            let a = GOLD * i as f32;
            let d = up * a.cos() + side * a.sin();
            let end = (d * 0.54 + n * 0.48 + Y * 0.28) * h * g.range(0.57, 1.23);
            let color = tint.lerp(sun, g.range(0.19, 0.67));
            lamina(
                m,
                spray,
                end,
                n.cross(d) * h * 0.102,
                h * 0.11,
                color,
                BROAD,
                0.18,
            );
        }
        if n.y > 0.78 && g.chance(0.31) {
            let q = root + (n * 0.61 + Y * 0.42) * h;
            pedicel(m, root, q, h * 0.016, tint, 0.041);
            flower(m, q, h * 0.13, red, g.f32() * TAU);
        }
    });
}

fn outcrops(m: &mut Mesh, isle: atoll::Island) {
    let first = m.vtx.len();
    let salt = world::mix(isle.seed ^ DRIFTS ^ 71) as u32;
    let mut candidates = Vec::new();
    let reach = isle.extent() - 2.;
    let bins = |q: f32| ((q - reach) / 64.).floor() as i32..=((q + reach) / 64.).floor() as i32;
    let mut g = Rng::new(pass_key(isle, DRIFTS, 0x726f636b));
    for x in bins(isle.o.x) {
        for z in bins(isle.o.z) {
            terrain::visit_faces(x, z, |[a, b, c], n| {
                if n.y < 0.014 || n.y > 0.81 || a.y < 1.56 || g.below(6) != 0 {
                    return;
                }
                let p = (a + b + c) / 3.;
                let radius = (p - isle.o).with_y(0.).length();
                if !(21.0..reach).contains(&radius) || crate::island::temples::reserved(p) || crate::island::garrison::sites::street(p) {
                    return;
                }
                let extent = (b - a).cross(c - a).length();
                if extent < 0.045 {
                    return;
                }
                let seams = vnoise2((p.x + p.z * 0.38) * 0.22, p.y * 0.49 + p.z * 0.113, salt);
                let damp = vnoise2(p.x * 0.27 + p.y * 0.026, p.z * 0.31, salt ^ 511);
                let coverage =
                    ramp(0.41, 0.61, 0.34 * seams + 0.66 * damp) * (0.41 + extent.min(0.76));
                if !g.chance(coverage) {
                    return;
                }
                let key = g.next_u64();
                candidates.push((key, p, n))
            });
        }
    }
    // Shuffle before thinning. Otherwise iteration order favours southwest
    // bluffs whenever the island has more usable faces than the art budget.
    candidates.sort_by_key(|c| c.0);
    let mut positions = Vec::<Vec3>::new();
    for (key, p, n) in candidates {
        if m.vtx.len() - first > 148_000 {
            return;
        }
        if positions.iter().any(|q| q.distance_squared(p) < 0.63) {
            continue;
        }
        // Keep the plants on the surface that receives daylight, off the
        // underside of the caves and away from the edges of the trail.
        if (p.y - terrain::rock_top(p.x, p.z)).abs() > 0.28 {
            continue;
        }
        let (u, v) = isle.local(p);
        if sample(isle, u, v).trail > 0.21
            || n.y < 0.19
            || (p.y < 4.61 && crate::island::littoral::sample(p, n.y).is_some())
        {
            continue;
        }
        positions.push(p);
        let mut g = Rng::new(key);
        if world::active().generator >= 10 && g.chance(0.88) {
            let h = g.range(0.53, 1.58);
            if n.y > 0.29 && g.chance(0.69) {
                canopy::cascade(m, p, n, h, &mut g)
            } else {
                canopy::fringe(m, p, n, h, &mut g)
            }
        } else {
            seam(m, p, n, p.y > 15., &mut g)
        }
    }
}

// Try the wet and dry margins of each route as well as the rest of the
// island. A separate first pass gives rare habitats room in the mesh.
pub(super) fn populate(m: &mut Mesh, isle: atoll::Island) {
    outcrops(m, isle);
    let start = m.vtx.len();
    let mut occupied = Vec::<(Vec3, f32)>::new();
    let mut counts = [0u32; 15];
    let salt = world::mix(DRIFTS ^ isle.seed) as u32;
    let mut pool = Vec::new();
    for i in 0..2340 {
        let mut g = Rng::new(pass_key(isle, DRIFTS, i));
        let point = match i % 12 {
            0..=2 => {
                let centre = upland::anchor(isle, g.below(6));
                centre + ray(g.f32() * TAU) * g.range(1.87, 10.4)
            }
            3..=6 => {
                let trail = upland::trail(isle, g.below(9));
                let j = g.below(7);
                let side = (trail[j + 1] - trail[j]).cross(Y).normalize_or_zero();
                let edge = side * g.range(1.6, 5.6) * if g.chance(0.5) { 1. } else { -1. };
                trail[j].lerp(trail[j + 1], g.f32()) + edge
            }
            7 => vec3(g.sym() * 23., 0., g.sym() * 23.),
            _ => ray(g.f32() * TAU) * (isle.extent() - 4.) * g.f32().sqrt(),
        };
        let (u, v) = (point.x, point.z);
        if u.abs() < 1.66 || sample(isle, u, v).trail > 0.17 {
            continue;
        }
        let Some((q, n)) = ground(isle.point(u, v, 0.), 0.49) else {
            continue;
        };
        let kind = upland::zone(isle, u, v).kind;
        let freq = if matches!(kind, Wildflowers | CloudForest | AlpineMeadow | FernGully) {
            0.86
        } else {
            0.59
        };
        let field = vnoise2((u - 0.42 * v) * 0.123, (v + 0.42 * u) * 0.19, salt);
        if !g.chance(
            (freq * ramp(0.12, 0.68, field) + 0.08) * crate::island::bloom_patch(q, n.y, isle.seed),
        ) {
            continue;
        }
        let span = match kind {
            Grassland | Wildflowers | AlpineMeadow | Savanna => g.range(0.87, 1.66),
            CliffGarden | Limestone | Sinkhole => g.range(0.53, 0.91),
            _ => g.range(0.74, 1.37),
        };
        if occupied
            .iter()
            .any(|(o, r)| q.distance_squared(*o) < (span + *r).powi(2))
        {
            continue;
        }
        occupied.push((q, span));
        let place = &mut counts[kind as usize];
        pool.push((*place < 4, q, n, kind, g.next_u64()));
        *place += 1;
    }
    for rare in [true, false] {
        for &(early, p, n, kind, key) in &pool {
            if early != rare {
                continue;
            }
            if m.vtx.len() - start > PATCH_BUDGET - 8700 {
                return;
            }
            plant(m, isle, p, n, kind, &mut Rng::new(key));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inherited_flower_forms_change_silhouettes_and_keep_stable_addresses() {
        for family in [
            0x48454c49, 0x504f5059, 0x4c555049, 0x49524953, 0x53484945, 0x42524143, 0x46524f4e,
        ] {
            let mut extent = [None; 3];
            for i in 0..96 {
                let p = vec3(i as f32 * 1.319, 1., 28.3 - i as f32 * 2.507);
                let form = variety(p, family);
                assert_eq!(form, variety(p, family));
                if extent[form].is_some() {
                    continue;
                }
                let mut m = Mesh::default();
                let mut rng = Rng::new(23486);
                let c = rgb(0x799640);
                match family {
                    0x48454c49 => heliconia(&mut m, p, 1., Vec3::X, true, &mut rng),
                    0x504f5059 => poppy(&mut m, p, 1., c, Vec3::X, &mut rng),
                    0x4c555049 => lupine(&mut m, p, 1., c, Vec3::Z, &mut rng),
                    0x49524953 => iris(&mut m, p, 1., c, &mut rng),
                    0x53484945 => shield(&mut m, p, 1., &mut rng),
                    0x42524143 => understory::bromeliad(&mut m, p, 1., &mut rng),
                    _ => canopy::brake(&mut m, p, 1., false, &mut rng),
                }
                assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
                let r = m.vtx.iter().fold(Vec3::ZERO, |sum, vertex| {
                    assert!(Vec3::from(vertex.n).is_normalized());
                    sum + (Vec3::from(vertex.p) - p).abs()
                }) / m.vtx.len() as f32;
                extent[form] = Some(r);
            }
            let [a, b, c] = extent.map(Option::unwrap);
            assert!(
                a.distance(b) > 0.001 && a.distance(c) > 0.001 && b.distance(c) > 0.001,
                "{family} {extent:?}"
            );
        }
    }
    #[test]
    fn flower_spikes_clear_the_lean_of_an_overhanging_trunk() {
        let mut m = Mesh::default();
        let p = vec3(43., 1., 72.);
        m.block(p + Y * 1.3 + Vec3::X * 0.43, 0.29);
        assert!(trunk_in_way(&m, p, 1.12));
        assert!(!trunk_in_way(&m, p, 0.31));
        assert!(!trunk_in_way(&m, p + Vec3::Z * 1.42, 1.12));
    }
    #[test]
    fn cliff_planting_holds_to_the_face_and_has_no_solid_geometry() {
        for (h, n) in [
            (3., vec3(0.89, 0.46, -0.43)),
            (21., vec3(0.07, 0.016, 0.956)),
        ] {
            let n = n.normalize();
            let p = vec3(-52., h, 77.);
            let mut m = Mesh::default();
            seam(&mut m, p, n, h > 15., &mut Rng::new(2665));
            assert!(m.blocks.is_empty() && !m.idx.is_empty());
            assert!(m.vtx.iter().any(|v| Vec3::from(v.p).distance(p) < 0.11));
            for v in &m.vtx {
                assert!(Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized());
                assert_eq!((v.mat, v.motion[3]), (LEAF, -7.))
            }
        }
    }
    #[test]
    fn each_habitat_has_safe_flexible_groups() {
        for (k, kind) in [
            CloudForest,
            FernGully,
            OrchidWood,
            Grassland,
            Wildflowers,
            Savanna,
            Crags,
            AlpineMeadow,
            PineRidge,
            Dunes,
            PalmBay,
            SaltScrub,
            CliffGarden,
            Sinkhole,
            Limestone,
        ]
        .into_iter()
        .enumerate()
        {
            let mut g = Rng::new(k as u64);
            let mut m = Mesh::default();
            for variant in 0..4 {
                let bed = Colony {
                    kind,
                    variant,
                    tint: understory::color(kind),
                    petals: rgb(0xffcb65),
                    wind: ray(0.42),
                };
                for i in 0..8 {
                    bed.grow(
                        &mut m,
                        vec3(i as f32, 0., variant as f32),
                        vec3(0.47, 0.84, 0.39).normalize(),
                        0.97,
                        i,
                        &mut g,
                    );
                }
            }
            assert!(m.vtx.len() > 850);
            assert!(m.blocks.is_empty());
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
            for v in m.vtx {
                assert!(Vec3::from(v.n).is_normalized() && Vec3::from(v.p).is_finite());
                assert_eq!((v.mat, v.motion[3]), (LEAF, -7.));
                assert!(v.motion.iter().all(|v| v.is_finite()));
            }
        }
    }
}
