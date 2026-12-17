//! Vegetation in the island study. All roots are sampled from the finished
//! geology. Clusters share pigments, but individual fronds grow independently.
use super::{atoll, terrain, world, Mesh};
pub(crate) mod benthic;
mod colonies;
pub(crate) use colonies::{drum, ledge, tidepool};
mod caves;
pub(super) use caves::animal_model;
pub(crate) mod ecology;
mod forest;
mod terrestrial;
mod wayside;
mod scans;
pub(super) use forest::seabed_light;
mod water;
mod recruits;
pub(super) use recruits::{recruits_tip, regrowth};
use crate::util::Rng;
use glam::{vec3, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
pub(crate) use water::border_routes;
pub(super) use water::entrances;
pub use water::tile;

const Y: Vec3 = Vec3::Y;
const GOLD: f32 = 2.399963;
const BARK: f32 = 4.;
const LEAF: f32 = 5.;
const CORAL: f32 = 6.;
const KELP: f32 = 7.;
const LIGHT: f32 = 8.;
const SHELL: f32 = 9.;

// Each planting has a stable address. A rejection, a changed crown or a
// different visiting order cannot consume a neighbour's random sequence.
// Generator 1 retains the pilot's original continuous streams exactly.
fn address(layer: u64, x: f32, z: f32, slot: usize) -> u64 {
    let seed = world::active().seed;
    world::key(
        seed,
        0x504c_414e_5400_0000 | layer,
        (x * 32.).round() as i32,
        (z * 32.).round() as i32,
        slot as u64,
    )
}
fn reset(g: &mut Rng, layer: u64, x: f32, z: f32, slot: usize) {
    if world::active().generator > 1 {
        *g = Rng::new(address(layer, x, z, slot));
    }
}

fn rgb(hex: u32) -> Vec3 {
    vec3(
        (hex >> 16) as f32,
        ((hex >> 8) & 255) as f32,
        (hex & 255) as f32,
    ) / 255.
}
fn ray(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
fn root(x: f32, z: f32) -> Vec3 {
    vec3(x, terrain::rock_top(x, z), z)
}
fn stitch(m: &mut Mesh, k: u32, w: u32) {
    m.quad(k - w - 1, k - w, k, k - 1);
}
// A varying cross section along a material spine, with a transported frame
// so small changes of heading do not twist the highlights.
fn pipe(
    m: &mut Mesh,
    sides: u32,
    mat: f32,
    rows: u32,
    point: impl Fn(f32) -> (Vec3, f32, Vec3, f32),
) {
    let mut axis = Vec3::Z;
    let dt = 1. / rows as f32;
    for i in 0..=rows {
        let t = i as f32 * dt;
        let (p, r, c, ao) = point(t);
        let d =
            (point((t + dt * 0.5).min(1.)).0 - point((t - dt * 0.5).max(0.)).0).normalize_or_zero();
        axis = (axis - d * d.dot(axis)).normalize_or_zero();
        if axis == Vec3::ZERO {
            axis = Vec3::X
        }
        let side = d.cross(axis);
        let mut first = 0;
        for j in 0..sides {
            let a = j as f32 * TAU / sides as f32;
            let n = axis * a.cos() + side * a.sin();
            let k = m.v(p + r * n, n, c, mat, ao);
            if j == 0 {
                first = k
            }
            if i > 0 && j > 0 {
                stitch(m, k, sides)
            }
        }
        if i > 0 {
            let k = first + sides - 1;
            m.quad(k - sides, first - sides, first, k);
        }
        if i == rows {
            let tip = m.v(p + d * r * 0.58, d, c, mat, ao);
            for j in 0..sides {
                m.tri(first + j, first + (j + 1) % sides, tip)
            }
        }
    }
}
fn twig(m: &mut Mesh, p: Vec3, q: Vec3, r: f32, s: f32, a: Vec3, b: Vec3, mat: f32) {
    pipe(m, 5, mat, 1, |t| {
        (p.lerp(q, t), r + (s - r) * t, a.lerp(b, t), 0.76 + 0.24 * t)
    });
}
// Keep the four stipe channels available for wind, contact and
// clearance. Store blade coordinates and the original blue pigment in
// 24 exact integer bits, decoded before interpolation in vs_land.
// Negative blue is reserved for this family of kelp vertices.
fn lamina(mut color: Vec3, across: f32, along: f32) -> Vec3 {
    let x = (64. + across.clamp(-1., 1.) * 63.).round() as u32;
    let y = (along.clamp(0., 1.) * 127.).round() as u32;
    let blue = (color.z * 512.).round().clamp(0., 1023.) as u32;
    color.z = -((1 + x + (y << 7) + (blue << 14)) as f32);
    color
}

#[test]
fn moving_blade_coordinates_preserve_pigment_and_endpoints() {
    // Mirror the WGSL unpacking at the largest representable code too.
    for x in [-1.0f32, -0.87, -0.22, 0., 0.22, 0.87, 1.] {
        for t in [0.0f32, 0.38, 0.71, 1.] {
            for blue in [0.0f32, 0.011, 0.52, 1., 1.99, 1023. / 512.] {
                let c = lamina(vec3(0.19, 0.79, blue), x, t);
                let code = (-c.z - 1.) as u32;
                assert!(c.z < 0. && c.x == 0.19 && c.y == 0.79);
                assert!(((code & 127) as f32 - 64. - x * 63.).abs() <= 0.501);
                assert!((((code >> 7) & 127) as f32 - t * 127.).abs() <= 0.501);
                assert!(((code >> 14) as f32 / 512. - blue).abs() <= 0.001);
            }
        }
    }
}

// A curved, keeled blade. A brighter central rib and asymmetric lower edges
// remain visible on the reverse side of a frond.
fn blade(
    m: &mut Mesh,
    p: Vec3,
    reach: Vec3,
    bend: Vec3,
    width: Vec3,
    base: Vec3,
    tip: Vec3,
    mat: f32,
    flex: f32,
    amp: f32,
    rows: u32,
) {
    if mat == KELP && flex == 0. && rows <= 6 && world::active().generator >= 5 {
        grass_blade(m, p, reach, bend, width, base, tip, amp);
        return;
    }
    let side = width.normalize_or_zero();
    let mut prior = 0;
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        let dir = (reach + bend * (1. - 2. * t)).normalize_or_zero();
        let mut n = dir.cross(side).normalize_or_zero();
        if n.y < 0. {
            n = -n
        }
        let f = flex + t * amp;
        let heave = (PI * t).sin().max(0.);
        let breadth = (0.23 * (1. - t) + 0.018 + 0.86 * heave.sqrt()) * width;
        let mid = p + reach * t + bend * t * (1. - t);
        let c = base.lerp(tip, t.sqrt());
        let w = side * 0.39;
        let ridge = n * breadth.length() * 0.235;
        let paint = |color: Vec3, x: f32| {
            if mat == KELP {
                lamina(color, x, t)
            } else {
                color
            }
        };
        let l = m.v(
            mid - breadth,
            (n - w).normalize_or_zero(),
            paint(c * 0.83, -1.),
            mat,
            f,
        );
        m.v(mid + ridge, n, paint(c, 0.), mat, f);
        m.v(
            mid + breadth,
            (n + w).normalize_or_zero(),
            paint(c * 0.91, 1.),
            mat,
            f,
        );
        if i > 0 {
            m.quad(prior, prior + 1, l + 1, l);
            m.quad(prior + 1, prior + 2, l + 2, l + 1)
        }
        prior = l;
    }
}

// The short meadow and limestone recruits can be a few centimetres
// from the camera. Keep their original arcs and tips but sample the arc
// densely enough to roll over in the current without a sharp elbow.
fn grass_blade(
    m: &mut Mesh,
    p: Vec3,
    reach: Vec3,
    bend: Vec3,
    width: Vec3,
    base: Vec3,
    tip: Vec3,
    amp: f32,
) {
    let w = width.length();
    let span = reach.length();
    let side = width.normalize_or(Vec3::X);
    let phase = p.x * 0.47 + p.z * 0.23 + side.z * 3.4 + side.x;
    let rows = if span > 0.49 || w > 0.061 {
        15
    } else if span > 0.24 {
        10
    } else {
        6
    };
    let cuts = if w > 0.048 { 4 } else { 2 };
    // Without a holdfast, a passing swimmer could displace the tip of
    // a tiny shoot by over a metre. Use the same short-shoot response
    // and clearance budget as nearby runners. A stipe can still supply
    // a common parent hinge after the whole thicket has been assembled.
    let height = span.clamp(0.055, 0.56);
    let light = tip.lerp(rgb(0xe1f7a1), 0.32);
    for row in 0..=rows {
        let t = row as f32 / rows as f32;
        let center = p + reach * t + bend * t * (1. - t);
        let tangent = (reach + bend * (1. - 2. * t)).normalize_or(Y);
        let face = tangent
            .cross(side)
            .normalize_or(tangent.any_orthonormal_vector());
        let turn = 0.49 * t * (4.61 * t + phase).sin();
        let u = face.cross(tangent) * turn.cos() + face * turn.sin();
        let n = tangent.cross(u);
        let scale = 0.23 * (1. - t) + 0.018 + 0.86 * (PI * t).sin().max(0.).sqrt();
        let color = base.lerp(tip, t.sqrt()) * (0.79 + 0.18 * t + 0.048 * (phase + 16. * t).cos());
        for k in 0..=cuts {
            let x = 2. * k as f32 / cuts as f32 - 1.;
            let edge = x.abs();
            let wave = (phase + t * 12.7 + x * 0.93).sin();
            let fold = 0.16 + 0.072 * wave;
            let q =
                center + w * scale * (u * (x * (0.962 + 0.034 * wave)) + n * ((1. - x * x) * fold));
            let normal = (n + u * (2. * x * fold)).normalize_or(n);
            let vein = if k == cuts / 2 {
                0.21
            } else if edge > 0.95 {
                0.12
            } else {
                0.
            };
            let ink = color.lerp(light, vein * t.sqrt()) * (1. + 0.044 * wave - 0.12 * edge);
            let i = m.v(q, normal, lamina(ink, x, t), KELP, amp * t);
            m.motion([p.x, p.z, 1., height]);
            if row > 0 && k > 0 {
                m.quad(i - cuts - 2, i - 1, i, i - cuts - 1);
            }
        }
    }
}

#[test]
fn rooted_grass_tracks_short_shoot_instead_of_canopy() {
    let p = vec3(19.71, -3.2, -193.6);
    for h in [0.14, 0.38, 1.3] {
        let mut m = Mesh::default();
        grass_blade(
            &mut m,
            p,
            Y * h,
            (Y - Vec3::X) * h,
            Vec3::Z * h * 0.08,
            rgb(0x28444b),
            rgb(0x72d696),
            0.54,
        );
        assert!(m.vtx.len() >= 21);
        assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
        assert_eq!(m.vtx[0].aux, 0.);
        for v in m.vtx {
            assert_eq!(v.motion, [p.x, p.z, 1., h.min(0.56)]);
            assert!(Vec3::from(v.n).is_normalized());
            assert!(Vec3::from(v.p).distance(p) < 1.1 * h);
        }
    }
}

fn palm(m: &mut Mesh, p: Vec3, h: f32, lean: Vec3, g: &mut Rng) {
    let first = m.vtx.len();
    palm_mesh(m,p,h,lean,g);
    if m.vtx.len() > first && world::active().generator >= 7 {
        m.tree_record(address(0x44, p.x, p.z, 0), first, m.blocks.len(), p, h, "Palm", None);
    }
}

fn palm_mesh(m: &mut Mesh, p: Vec3, h: f32, lean: Vec3, g: &mut Rng) {
    if crate::island::temples::reserved(p)
        || crate::island::temples::reserved(p + lean * h)
        || crate::island::garrison::sites::street(p)
        || crate::island::garrison::sites::street(p + lean * h)
        || crate::island::littoral::sample(p,1.).is_some_and(|b| b.scrub < 0.36)
        || ecology::reserved(p + Y * h * 0.45, h * 0.74)
    {
        return;
    }
    let phase = g.f32() * TAU;
    let radial = ray(phase);
    let trunk = |t: f32| {
        p + Y * ((t - 0.041) * h)
            + lean * h * (1.1 * t * t - 0.1 * t)
            + radial * (t * PI).sin() * (0.044 * h)
    };
    let bark = rgb([0xb29167, 0xa68362, 0x94735b, 0x907468][g.below(4)]);
    let r = (h * 0.0148).clamp(0.105, 0.254);
    pipe(m, 8, BARK, 34, |t| {
        let ridges = (t * 17. * TAU).cos();
        let size = 1.03 + 0.74 * (-17. * t).exp() - 0.23 * t + 0.05 * ridges;
        (
            trunk(t),
            r * size,
            bark * (0.93 + 0.066 * ridges - 0.34 * t.powi(9)),
            0.85 + 0.12 * t,
        )
    });
    let high = trunk(1.);
    let reach = (h * 0.396).clamp(2.65, 5.6);
    let lime = rgb([0xb8c744, 0xa3c546, 0xabbd52, 0x95be54][g.below(4)]);
    let dry = g.below(3);
    for leaf in 0..13 {
        let a = phase + leaf as f32 * GOLD + g.sym() * 0.21;
        let d = ray(a);
        let side = ray(a + FRAC_PI_2);
        let y = leaf as f32 / 12.;
        let len = reach * g.range(0.83, 1.14);
        let arc = (1.19 - 0.3 * y) * len;
        let rise = len * (1.27 * y - 0.71 + g.sym() * 0.19);
        let drift = g.sym() * 0.2;
        let path = |t: f32| {
            high + Y * ((y - 0.71) * r * 3. + rise * t + arc * t * (1. - t) * 1.65)
                + len * t * (d * (0.95 - 0.62 * y.powi(4)) + side * (drift * t))
        };
        let shade = if leaf < dry {
            rgb(0xb08a50)
        } else {
            rgb(0x196037).lerp(lime, 0.19 + 0.66 * y)
        };
        pipe(m, 4, LEAF, 9, |t| {
            (
                path(t),
                len * (0.014 - 0.011 * t),
                shade.lerp(lime, 0.21),
                t * t * 0.56,
            )
        });
        // Separated leaflets twist and droop progressively, especially low
        // on the crown. The back-lit gaps give the palms their silhouette.
        let count = if p.z > 6. { 18 } else { 13 };
        for j in 0..count {
            let t = 0.085 + 0.88 * j as f32 / count as f32;
            let tangent = (path(t + 0.01) - path(t)).normalize();
            let spread = len * (0.034 + 0.143 * (PI * t).sin().sqrt()) * (1.03 - 0.17 * y);
            for sign in [-1., 1.] {
                if leaf < dry && g.chance(0.19) {
                    continue;
                }
                let b = t + g.sym() * 0.012;
                let foot = path(b);
                let lift = g.sym() * 0.14 + 0.14 * y - 0.57;
                let wide = spread * g.range(0.86, 1.05);
                let end = foot + wide * (sign * side + Y * lift) + tangent * (0.64 * spread);
                let rib = foot.lerp(end, 0.44) + Y * spread * 0.21;
                let off = tangent * len * g.range(0.023, 0.041);
                let lit = shade.lerp(lime, g.range(0.06, 0.31));
                let n = (Y * 0.96 + side * sign * 0.52 + d * (t - 0.36)).normalize();
                let v = t * t * 0.56;
                let k = m.v(foot - off * 0.69, n, shade * 0.71, LEAF, v);
                m.v(foot + off * 0.55, n, shade * 0.81, LEAF, v);
                m.v(rib + off, n, lit, LEAF, v + 0.14);
                m.v(rib - off, n, lit * 0.79, LEAF, v + 0.14);
                m.v(
                    end,
                    (n + side * sign * 0.61).normalize(),
                    lit,
                    LEAF,
                    v + 0.38,
                );
                m.quad(k, k + 1, k + 2, k + 3);
                m.tri(k + 3, k + 2, k + 4);
            }
        }
    }
    for j in 0..7 {
        let a = phase + GOLD * j as f32;
        let p = high + ray(a) * r * 1.36 - Y * r * (1.46 + g.f32() * 1.7);
        pipe(m, 5, BARK, 3, |t| {
            (
                p + Y * (t - 0.45) * r * 1.77,
                r * (0.28 + 0.6 * (PI * t).sin()),
                rgb(0x817432),
                0.69 + t * 0.25,
            )
        });
    }
}

// Wind-sheared pandanus and bird's nest ferns, mixed with red bracts.
fn tuft(m: &mut Mesh, p: Vec3, r: f32, g: &mut Rng) {
    if crate::island::temples::reserved(p) || crate::island::garrison::sites::street(p) || crate::island::littoral::sample(p,1.).is_some() || ecology::reserved(p, r * 1.28) {
        return;
    }
    let start = g.f32() * TAU;
    let color = rgb([0xa6bf4e, 0x5aab4b, 0x579f45, 0x9fc143, 0x47926a, 0x7fa633][g.below(6)]);
    let width = g.range(0.057, 0.207);
    let count = 9 + g.below(6);
    for j in 0..count {
        let a = start + GOLD * j as f32;
        let y = (j as f32 + 0.5) / count as f32;
        let d = ray(a);
        let len = r * g.range(0.7, 1.13);
        blade(
            m,
            p - Y * r * 0.09,
            (d * (1.08 - 0.7 * y) + Y * (0.15 + y)) * len,
            (Y - d * 0.47) * len * (1.27 - 0.82 * y),
            ray(a + FRAC_PI_2) * len * width,
            rgb(0x0f4234),
            color * g.range(0.75, 1.06),
            LEAF,
            0.,
            0.37,
            3,
        );
    }
    if g.chance(0.115) {
        let q = p + Y * 1.28 * r;
        let stem = m.vtx.len();
        twig(
            m,
            p,
            q,
            0.026 * r,
            0.011 * r,
            rgb(0x4a774b),
            rgb(0xec4a24),
            BARK,
        );
        if world::active().generator >= 7 {
            // A flower stalk should not turn a low rosette into a bollard.
            for v in &mut m.vtx[stem..] {
                v.mat = LEAF;
                v.aux = 0.025;
                v.motion = [0.71, 0.5, 2., -7.];
            }
        }
        for j in 0..8 {
            let t = j as f32 / 8.;
            let a = start + GOLD * j as f32;
            let foot = q - Y * r * 0.41 * (1. - t);
            blade(
                m,
                foot,
                (Y * 0.136 + ray(a) * 0.16 * (1. - t)) * r,
                Y * r * 0.03,
                ray(a + FRAC_PI_2) * r * 0.065,
                rgb(0xff4327),
                rgb(0xffab26),
                LEAF,
                0.,
                0.036,
                2,
            );
        }
    }
}

fn island_strand(seed: u64, p: Vec3) -> bool {
    (-23.0..39.).contains(&p.x)
        && (-45.0..-11.).contains(&p.z)
        && super::lagoon::inlet(seed, p) > 0.19
}

// A pandanus in the gap beneath two palms. Aerial roots find their own
// points on the dry bank while the forked stem leans out toward the sun.
fn screw_pine(m: &mut Mesh, p: Vec3, d: Vec3, h: f32, g: &mut Rng) {
    if crate::island::temples::reserved(p) || crate::island::garrison::sites::street(p) || crate::island::littoral::sample(p,1.).is_some() || ecology::reserved(p + Y * h * 0.43, h) {
        return;
    }
    let phase = g.f32() * TAU;
    let wood = rgb(0x714938);
    let bark = rgb(0xb39364);
    let trunk = |t: f32| p + h * (Y * (t * 0.72 - 0.077) + d * (t * 0.29 + t * t * 0.07));
    pipe(m, 7, BARK, 13, |t| {
        let ring = (18. * PI * t).cos();
        (
            trunk(t),
            h * (0.05 - 0.022 * t + ring * 0.003),
            wood.lerp(bark, 0.51 + ring * 0.24),
            0.69 + 0.23 * t,
        )
    });
    for j in 0..8 {
        let toward = ray(phase + j as f32 * GOLD);
        let end = p + toward * h * g.range(0.19, 0.43);
        let (foot, n) = terrain::bed_contact(end.x, end.z);
        if foot.y < 0.53 || n.y < 0.6 || (foot.y - p.y).abs() > 0.27 * h {
            continue;
        }
        let at = trunk(g.range(0.45, 0.76));
        pipe(m, 5, BARK, 5, |t| {
            (
                at.lerp(foot - Y * 0.052, t) + toward * h * 0.27 * t * (1. - t),
                h * (0.026 - 0.014 * t),
                bark.lerp(wood, t),
                0.9 - 0.3 * t,
            )
        });
    }
    let color = rgb([0x43834b, 0x5a993f, 0x24866b][g.below(3)]);
    for j in 0..3 {
        let facing = ray(phase + j as f32 * GOLD);
        let start = trunk(0.62 + 0.11 * j as f32);
        let head = if j == 2 {
            trunk(1.)
        } else {
            let cap = start + h * (facing * 0.25 + Y * g.range(0.18, 0.34));
            twig(m, start, cap, h * 0.036, h * 0.027, wood, bark, BARK);
            cap
        };
        for k in 0..16 {
            let age = k as f32 / 15.;
            let dir = ray(phase + j as f32 * 0.69 + k as f32 * GOLD);
            let len = h * g.range(0.39, 0.6);
            let reach = len * (dir * (0.96 - 0.48 * age.powi(3)) + Y * (age * 1.18 - 0.52));
            let bend = len * (Y * (1.1 + 0.97 * (1. - age)) - dir * 0.18);
            let pigment = if k == 0 {
                bark
            } else {
                color.lerp(rgb(0xc5dc59), age * 0.61)
            };
            blade(
                m,
                head,
                reach,
                bend,
                dir.cross(Y) * len * 0.081,
                rgb(0x14412d),
                pigment * g.range(0.85, 1.11),
                LEAF,
                0.,
                0.54,
                6,
            );
        }
        if j == 1 && g.chance(0.54) {
            let core = head + h * (facing * 0.081 - Y * 0.108);
            twig(m, head, core, h * 0.012, h * 0.009, bark, bark, BARK);
            for k in 0..15 {
                let y = (k as f32 - 7.) * 0.127;
                let offset =
                    ray(phase + GOLD * k as f32) * 0.031 * (1. - y * y).sqrt() + Y * y * 0.044;
                pipe(m, 5, BARK, 3, |t| {
                    (
                        core + offset * h * (0.6 + t * 0.6),
                        h * (0.014 + 0.003 * (PI * t).sin()),
                        rgb(0xdb521f).lerp(rgb(0xffc641), t),
                        0.83,
                    )
                });
            }
        }
    }
}

// The forest behind the beach is permanent scenery. Plant it once, after
// the island crowns, so the same trunk stays over the water at any LOD.
fn strand(m: &mut Mesh, trunks: &mut Vec<Vec3>) {
    let seed = world::active().seed;
    for i in 0..720 {
        let mut g = Rng::new(world::key(seed, 0x737472616e64, 0, 0, i));
        let (x, z) = (g.range(-23., 39.), g.range(-45., -11.));
        if !island_strand(seed, vec3(x, 0., z)) {
            continue;
        }
        let (p, n) = terrain::bed_contact(x, z);
        if !(0.77..3.1).contains(&p.y)
            || n.y < 0.78
            || trunks.iter().any(|&q| p.distance_squared(q) < 14.)
        {
            continue;
        }
        let down = n.with_y(0.).normalize_or_zero();
        let lean = (down * 0.82 - Vec3::Z * 0.32 + ray(g.f32() * TAU) * 0.41).normalize_or_zero();
        let reach = g.range(0.14, 0.38);
        let height = g.range(5.4, 10.8);
        if ecology::reserved(p + Y * height * 0.45, height * 0.74) {
            continue;
        }
        palm(m, p, height, lean * reach, &mut g);
        trunks.push(p);
        // Ornamental shrubs and split leaves stay above the wash. A few
        // old leaning trees bear short offsets on the protected side.
        for k in 0..8 + g.below(7) {
            let delta = ray(GOLD * k as f32 + g.sym() * 0.43) * g.range(0.61, 3.24);
            let (q, up) = terrain::bed_contact(x + delta.x, z + delta.z);
            if q.y < 0.71 || (q.y - p.y).abs() > 1.4 || up.y < 0.68 {
                continue;
            }
            if k == 0 && q.y > 1.04 && g.chance(0.27) {
                palm(m, q, height * 0.69, delta.normalize() * 0.31, &mut g);
                trunks.push(q);
            } else if k == 2 && q.y > 0.84 {
                let mut pine = Rng::new(address(60, x, z, k));
                screw_pine(m, q, delta.normalize(), pine.range(1.81, 3.44), &mut pine);
            } else {
                tuft(m, q, g.range(0.34, 1.41) * q.y.min(1.25), &mut g);
            }
        }
    }
}

fn canopy(m: &mut Mesh, g: &mut Rng) {
    let mut trunks: Vec<Vec3> = Vec::new();
    for i in 0..520 {
        reset(g, 1, 0., 0., i);
        let x = g.range(-43., 43.);
        let z = if i < 72 {
            g.range(15., 30.)
        } else {
            g.range(-30., 30.)
        };
        let p = root(x, z);
        if p.y < 1.1 || p.y > 22. || trunks.iter().any(|q| q.distance_squared(p) < 13.) {
            continue;
        }
        let lean = vec3(x / 41., 0., z / 31.).normalize_or_zero() * g.range(0.1, 0.49)
            + ray(g.f32() * TAU) * 0.175;
        let h = if p.y > 10. {
            g.range(5., 8.9)
        } else {
            g.range(6.8, 14.4)
        };
        palm(m, p, h, lean, g);
        trunks.push(p);
        if trunks.len() >= 78 {
            break;
        }
    }
    if world::active().generator >= 5 {
        strand(m, &mut trunks);
    }
    // Low mounds at different elevations break up the tall crowns and
    // make the understorey readable between the trunks from sea level.
    for i in 0..1630 {
        reset(g, 2, 0., 0., i);
        let p = root(g.range(-44., 46.), g.range(-34., 33.));
        if p.y < 1.15 {
            continue;
        }
        let r = if p.y > 2.25 {
            g.range(0.64, 2.54)
        } else {
            g.range(0.28, 0.89)
        };
        tuft(m, p, r, g);
    }
    for i in 0..45 {
        reset(g, 3, 52., 8., i);
        let p = root(g.range(40., 63.), g.range(5., 11.));
        if p.y > 3. {
            tuft(m, p, g.range(0.45, 1.87), g);
        }
    }
}

// The broad brown-algae ribbons roll through the current. Vary the twist,
// scalloping, midrib and marginal color along their length. Unevenly spaced
// cross sections keep the thin yellow rib and creases distinct at eye level.
fn ribbon(
    m: &mut Mesh,
    foot: Vec3,
    reach: Vec3,
    bow: Vec3,
    span: Vec3,
    phase: f32,
    base: Vec3,
    tip: Vec3,
    flex: f32,
    amp: f32,
    rows: u32,
) {
    let width = span.length();
    let side = span.normalize();
    let curl = |t: f32| {
        foot + t * reach
            + bow * t * (1. - t)
            + side * width * t * ((9.4 * t + phase).sin() * 0.63 + 0.31 * (16.1 * t - phase).cos())
    };
    let crown = rgb(0xffde75);
    for row in 0..=rows {
        let t = row as f32 / rows as f32;
        let center = curl(t);
        let tangent = (curl(t + 0.01) - curl(t - 0.01)).normalize_or_zero();
        let face = tangent.cross(side).normalize_or_zero();
        let roll = 0.85 * (phase + 4.72 * t).sin() + 0.36 * (3.5 * phase + 11.1 * t).sin();
        let across = (side * roll.cos() + face * roll.sin()).normalize_or_zero();
        let n = tangent.cross(across).normalize_or_zero();
        let bend = (PI * t).sin().max(0.);
        let w = width * (0.068 * (1. - t) + 0.024 + 0.97 * bend.powf(0.69));
        let color = base.lerp(tip, t.sqrt()) * (1. + 0.071 * (t * 24.3 + phase).sin());
        for (col, u) in [-1f32, -0.87, -0.22, 0., 0.22, 0.87, 1.]
            .into_iter()
            .enumerate()
        {
            let e = u.abs();
            let wave = (t * 33.91 + phase + u * 1.12).sin() + 0.39 * (t * 49.1 - phase * 3.3).sin();
            let ripple = e * e * wave;
            let pos = center
                + w * (across * u * (1. + 0.12 * ripple)
                    + n * (0.29 * ripple - 0.31 * e + 0.053 * (1. - e) * wave));
            let normal = (n + across * u * (0.31 - 0.33 * wave) + tangent * ripple * 0.21)
                .normalize_or_zero();
            let pigment = if col == 3 {
                color.lerp(crown, 0.24)
            } else if e > 0.96 {
                color.lerp(crown, 0.145)
            } else {
                color * (0.79 + 0.086 * wave + 0.075 * e)
            };
            // Natural marginal tears cut through the ochre edge of mature blades.
            // Keep the midrib continuous and the hinge positions intact.
            let id = m.v(pos, normal, lamina(pigment, u, t), KELP, flex + amp * t);
            if row > 0 && col > 0 {
                let torn = (col == 1 || col == 6)
                    && t > 0.42
                    && t < 0.87
                    && (phase * 3.5 + t * 32.3 + u * 4.27).sin() > 0.85;
                if !torn {
                    stitch(m, id, 7);
                }
            }
        }
    }
}

fn kelp(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    if ecology::reserved(p + Y * h * 0.5, h * 0.59 + 0.6) {
        return;
    }
    let first = m.vtx.len();
    let modern = world::active().generator > 1;
    let angle = g.f32() * TAU;
    let s = ray(angle);
    let d = ray(angle + FRAC_PI_2);
    let base = rgb(0x254031);
    let tip = rgb([0xb1b34b, 0xdfab43, 0x88b057, 0x51a571, 0xc8a43c][g.below(5)]);
    let path = |t: f32| {
        p + Y * (h * t - 0.17)
            + h * t
                * (s * (0.074 * (t * 8. + angle).sin())
                    + vec3(0.123, 0., 0.06)
                    + d * 0.043 * (t * 6.).cos())
    };
    pipe(
        m,
        if modern { 7 } else { 4 },
        KELP,
        if modern { 23 } else { 15 },
        |t| (path(t), 0.039 - 0.021 * t, base.lerp(tip, t), t * 0.67),
    );
    let leaves = 12 + (h * 1.8) as usize;
    for j in 0..leaves {
        let t = 0.04 + 0.925 * j as f32 / leaves as f32;
        let a = angle + j as f32 * GOLD + g.sym() * 0.42;
        let len = g.range(0.63, 1.73) * (0.66 + 0.43 * (t * PI).sin());
        let q = path(t);
        let axis = ray(a);
        let reach =
            (axis * g.range(0.44, 1.) + Y * g.range(0.13, 0.71) + vec3(0.28, 0., 0.06)) * len;
        if modern {
            let bend = (Y * g.range(0.31, 1.17) + ray(a + FRAC_PI_2) * g.sym() * 0.43) * len;
            let lift = (reach + bend).normalize_or_zero();
            let stipe = q + lift * len * 0.085;
            let low = base.lerp(tip, 0.16 + 0.48 * t);
            let high = tip * g.range(0.75, 1.18);
            pipe(m, 5, KELP, 4, |s| {
                (
                    q.lerp(stipe, s),
                    (0.011 + 0.024 * (s * PI).sin()) * len,
                    low.lerp(high, s),
                    0.67 * t,
                )
            });
            ribbon(
                m,
                stipe,
                reach * 0.94,
                bend,
                ray(a + FRAC_PI_2) * len * g.range(0.071, 0.138),
                a,
                low,
                high,
                t * 0.67,
                0.25,
                if len > 1. { 13 } else { 10 },
            );
            continue;
        }
        blade(
            m,
            q,
            reach,
            Y * len * g.range(0.31, 1.17),
            ray(a + FRAC_PI_2) * len * g.range(0.063, 0.162),
            base.lerp(tip, 0.49 * t),
            tip * g.range(0.73, 1.05),
            KELP,
            0.67 * t,
            0.26,
            3,
        );
    }
    super::salvage::kelp(m, p, [path(0.5), path(1.)], 1.07, first);
}
fn grass(m: &mut Mesh, p: Vec3, r: f32, g: &mut Rng) {
    if ecology::reserved(p, r * 1.36) {
        return;
    }
    let start = g.f32() * TAU;
    let shade = rgb([0x80ac54, 0x4ab583, 0x5fa679, 0x8ab963, 0x92a852][g.below(5)]);
    for j in 0..9 {
        let a = start + j as f32 * GOLD;
        let len = r * g.range(0.57, 1.13);
        blade(
            m,
            p - Y * 0.046,
            (ray(a) * g.range(0.21, 0.68) + Y + Vec3::X * 0.23) * len,
            -Vec3::X * len * 0.49,
            ray(a + FRAC_PI_2) * len * 0.065,
            rgb(0x115048),
            shade,
            KELP,
            0.,
            0.33,
            2,
        );
    }
}
fn western_shelf(m: &mut Mesh, g: &mut Rng) {
    for i in 0..22 {
        reset(g, 4, -50., 28., i);
        let x = g.range(-65., -39.);
        let z = g.range(7., 47.);
        for j in 0..11 {
            reset(g, 5, x, z, j);
            let p = root(x + g.sym() * 4., z + g.sym() * 5.);
            if p.y > -2.5 || p.y < -21. {
                continue;
            }
            let h = (-p.y - 1.).min(14.) * g.range(0.32, 1.);
            kelp(m, p, h, g);
            grass(m, p, h * 0.088, g);
        }
    }
}

// Folded plate corals with a return lip, striped growth edge and fluted top.
fn plate(m: &mut Mesh, p: Vec3, r: f32, c: Vec3, tip: Vec3, phase: f32, lit: bool) {
    let shape = [
        (0.03, -0.29, 0.34),
        (0.54, -0.132, 0.58),
        (0.96, 0.044, 0.73),
        (1., 0.11, 1.),
        (0.94, 0.144, 1.),
        (0.49, 0.06, 0.81),
        (0.006, 0., 0.58),
    ];
    let mat = if lit { LIGHT } else { CORAL };
    let ribs = if world::active().generator > 1 {
        if r > 0.7 {
            57
        } else if r > 0.32 {
            36
        } else {
            25
        }
    } else if p.x.abs() < 14. && p.z > 35. && r > 0.66 {
        40
    } else {
        21
    };
    for j in 0..=ribs {
        let a = phase + TAU * j as f32 / ribs as f32;
        let d = ray(a);
        let scale = 1.
            + 0.124 * (3. * a + phase).sin()
            + 0.084 * (a * 7.).cos()
            + 0.048 * (a * 9. - phase).sin();
        let f = 0.11 * (5. * a + phase).sin() + 0.082 * (2. * a).cos() + 0.153 * (a + phase).sin();
        for (i, &(w, v, ao)) in shape.iter().enumerate() {
            let normal = if i < 3 {
                d * 0.31 - Y
            } else if i == 3 {
                d
            } else {
                Y - d * (0.23 + f)
            };
            let point = p + r * (d * w * scale + Y * (v + f * w));
            let hue = if i == 3 {
                tip
            } else if i == 4 {
                c.lerp(tip, 0.42)
            } else {
                c
            };
            let k = m.v(
                point,
                normal.normalize(),
                hue * (0.93 + 0.064 * (a * 15.).sin()),
                if i == 3 { mat } else { CORAL },
                ao,
            );
            if j > 0 && i > 0 {
                stitch(m, k, shape.len() as u32);
            }
        }
    }
}
fn stack(m: &mut Mesh, p: Vec3, r: f32, c: Vec3, tip: Vec3, lit: bool, g: &mut Rng) {
    let start = g.f32() * TAU;
    twig(
        m,
        p - Y * r * 0.19,
        p + Y * r * 0.88,
        r * 0.35,
        r * 0.19,
        c * 0.42,
        c,
        CORAL,
    );
    for j in 0..3 {
        let a = start + j as f32 * GOLD;
        let q = p + r * (ray(a) * 0.178 + Y * (0.16 + 0.353 * j as f32));
        plate(m, q, r * (1.18 - 0.21 * j as f32), c, tip, a, lit);
    }
    if r > 1.03 {
        m.block(p + Y * 0.52 * r, 0.69 * r);
    }
}
fn antlers(m: &mut Mesh, p: Vec3, r: f32, c: Vec3, tip: Vec3, lit: bool, g: &mut Rng) {
    let a = g.f32() * TAU;
    let live = if lit { LIGHT } else { CORAL };
    let start = p - Y * 0.12 * r;
    let n = 6 + g.below(5);
    for j in 0..n {
        let u = (j as f32 + 0.5) / n as f32;
        let dir = ray(a + GOLD * j as f32);
        let q = start + r * (Y * (0.36 + 0.52 * (1. - u) + g.sym() * 0.2) + dir * 0.72 * u);
        twig(m, start, q, r * 0.113, r * 0.068, c * 0.48, c, CORAL);
        for _ in 0..3 {
            let d = ray(g.f32() * TAU);
            let begin = q.lerp(start, g.f32() * 0.28);
            let end = begin + r * (Y * g.range(0.26, 0.65) + dir * u * 0.28 + d * 0.21);
            let joint = begin.lerp(end, 0.78);
            twig(
                m,
                begin,
                joint,
                0.072 * r,
                0.047 * r,
                c,
                c.lerp(tip, 0.42),
                CORAL,
            );
            twig(
                m,
                joint,
                end,
                0.047 * r,
                0.031 * r,
                c.lerp(tip, 0.42),
                tip,
                live,
            );
        }
    }
}
// Tube sponges flare outwards, with a bright collar and deep shaded throat.
fn chimneys(m: &mut Mesh, p: Vec3, r: f32, c: Vec3, tip: Vec3, lit: bool, g: &mut Rng) {
    let a = g.f32() * TAU;
    for i in 0..7 {
        let v = ray(a + GOLD * i as f32);
        let s = i as f32 / 7.;
        let h = r * g.range(0.65, 1.21) * (1.21 - s * 0.65);
        let radius = r * g.range(0.108, 0.208);
        let shape = [
            (0.66, -0.16, 0.39),
            (1.06, 0.52, 0.72),
            (0.96, 0.87, 0.96),
            (1.17, 1., 1.),
            (0.82, 1.02, 1.),
            (0.53, 0.72, 0.32),
            (0.01, 0.44, 0.22),
        ];
        let sides = if p.x.abs() < 14. && p.z > 35. && r > 0.66 {
            16
        } else {
            9
        };
        for j in 0..=sides {
            let theta = TAU * j as f32 / sides as f32;
            let d = ray(theta);
            for (k, &(w, t, ao)) in shape.iter().enumerate() {
                let n = if k < 3 {
                    d
                } else if k <= 4 {
                    Y
                } else {
                    -d
                };
                let q = p
                    + v * r * (0.32 + 0.43 * t) * s
                    + Y * h * t
                    + radius
                        * ((w * (1. + 0.043 * (theta * 5. + a).cos())) * d
                            + Y * 0.115 * t * (theta * 3. + a).sin());
                let edge = k == 3 || k == 4;
                let color = if edge {
                    tip
                } else if k > 4 {
                    c * 0.19
                } else {
                    c * (0.86 + 0.12 * (theta * 5.).cos())
                };
                let ix = m.v(q, n, color, if lit && edge { LIGHT } else { CORAL }, ao);
                if j > 0 && k > 0 {
                    stitch(m, ix, shape.len() as u32);
                }
            }
        }
    }
}

fn garden(m: &mut Mesh, center: Vec3, count: usize, scale: f32, cave: bool, g: &mut Rng) {
    let palette = if cave {
        [
            (0x2489a3, 0x6dffff),
            (0x993e94, 0xff6dd2),
            (0x6443b5, 0x79d6ff),
            (0x125f72, 0x30ffcc),
            (0x334583, 0xaf87ff),
            (0x9f4381, 0xffad65),
        ]
    } else {
        [
            (0xc34355, 0xffb97c),
            (0xd77d38, 0xffed98),
            (0x398986, 0x80f9d8),
            (0x7951aa, 0xe69afe),
            (0x397bb9, 0xb4f6ff),
            (0xd75272, 0xffd4a1),
        ]
    };
    let mode = g.below(3);
    let primary = g.below(palette.len());
    let a = TAU * g.f32();
    for i in 0..count {
        let t = i as f32 / count as f32;
        let q = center + ray(a + GOLD * i as f32) * scale * 4.4 * t.sqrt() * g.range(0.76, 1.17);
        let p = if cave {
            vec3(q.x, terrain::floor(q.x, q.z), q.z)
        } else {
            root(q.x, q.z)
        };
        if p.y > -0.92 || (cave && p.y > -25.) || (!cave && p.y < -28.) {
            continue;
        }
        if p.x.abs() < 2.6 && (p.z - 52.).abs() < 9. {
            continue;
        }
        let r = (scale * g.range(0.73, 1.52) * (1.13 - t * 0.67)).min((-p.y - 0.32) * 0.54);
        let (base, tip) = palette[if g.chance(0.61) {
            primary
        } else {
            g.below(palette.len())
        }];
        let c = rgb(base) * g.range(0.79, 1.11);
        let lit = cave || g.chance(0.22);
        match if g.chance(0.66) { mode } else { g.below(3) } {
            0 => stack(m, p, r, c, rgb(tip), lit, g),
            1 => antlers(m, p, r, c, rgb(tip), lit, g),
            _ => chimneys(m, p, r, c, rgb(tip), lit, g),
        }
        if !cave {
            for _ in 0..2 {
                let q = p + ray(g.f32() * TAU) * r * g.range(0.91, 1.64);
                let b = root(q.x, q.z);
                if b.y < -1.0 {
                    grass(m, b, g.range(0.19, 0.61), g);
                }
            }
        }
    }
}

// Shells are aligned to the slope, so their ridges stay visible in the wash.
fn scallop(m: &mut Mesh, p: Vec3, r: f32, a: f32, g: &mut Rng) {
    let first = m.vtx.len();
    let d = ray(a);
    let side = ray(a + FRAC_PI_2);
    let incline = |v: Vec3| {
        let q = p + v * r;
        let h = terrain::rock_top(q.x, q.z) - p.y;
        v + Y * (h / r)
    };
    let f = incline(d);
    let w = incline(side);
    if f.y.abs() > 0.39 || w.y.abs() > 0.39 {
        return;
    }
    let up = w.cross(f).normalize();
    let bottom = rgb([0xd59464, 0xae6653, 0xd2ad79, 0xae7c6e][g.below(4)]);
    for j in 0..=16 {
        let t = j as f32 / 16.;
        let theta = 2.38 * (t - 0.5);
        let axis = f * theta.cos() + w * theta.sin();
        let ridge = j % 2 == 1;
        let n = (up + axis * 0.32 + w * if ridge { -0.18 } else { 0.18 }).normalize();
        for (i, &(l, h)) in [(0.024, -0.038), (0.52, 0.25), (0.84, 0.155), (1., 0.012)]
            .iter()
            .enumerate()
        {
            let q = p + r * (axis * l + up * (h + if ridge { 0.078 } else { 0.014 }));
            let color = bottom.lerp(
                rgb(0xffedc8),
                if i == 3 {
                    0.9
                } else if ridge {
                    0.59
                } else {
                    0.19
                },
            );
            let k = m.v(q, n, color, SHELL, 0.95);
            if i > 0 && j > 0 {
                stitch(m, k, 4);
            }
        }
    }
    super::salvage::shell(m, p, r, first);
}

fn tide_line(m: &mut Mesh, g: &mut Rng) {
    for i in 0..127 {
        reset(g, 6, 0., 46., i);
        let x = g.range(-33., 34.);
        let z = g.range(25., 57.);
        for j in 0..4 {
            reset(g, 7, x, z, j);
            let p = root(x + g.sym() * 0.87, z + g.sym() * 0.82);
            if p.y > 1.47 || p.y < -12. {
                continue;
            }
            if p.y < -1.3 && g.chance(0.4) {
                grass(m, p, g.range(0.18, 0.49), g);
            } else {
                scallop(m, p, g.range(0.066, 0.27), g.f32() * TAU, g);
            }
        }
    }
}

fn reef(m: &mut Mesh, g: &mut Rng) {
    // A broad channel of white sand runs back to the island between
    // staggered shoulders of reef. Keep the initial route open for a swim.
    for (x, z, s) in [
        (-5.2, 49.2, 1.48),
        (6., 48., 1.61),
        (-10.3, 44., 1.23),
        (10.5, 42., 1.38),
        (-5.5, 40., 0.98),
        (4.9, 39., 0.96),
        (-13., 54., 1.18),
        (14., 57., 1.17),
        (-7., 60., 1.42),
        (5., 62., 1.14),
        (-19., 41., 1.22),
        (20., 44., 1.41),
        (28., 49., 1.55),
        (31., 41., 1.23),
        (36., 39., 1.31),
        (46., 40., 1.23),
        (52., 46., 1.54),
        (53., 55., 1.17),
        (46., 61., 1.48),
        (36., 63., 1.41),
        (46., 17., 1.16),
        (57., 16., 1.38),
        (56., 0., 1.32),
        (48., 0., 1.12),
    ] {
        garden(m, vec3(x, 0., z), 17, s, false, g);
    }
    for i in 0..59 {
        let a = i as f32 * GOLD;
        let radius = g.range(5., 26.);
        let q = ray(a) * vec3(43. + radius, 0., 32. + radius);
        if q.z > 32. && q.x.abs() < 17. {
            continue;
        }
        garden(m, q, 7, g.range(0.71, 1.58), false, g);
    }
    for i in 0..22 {
        let x = g.range(43., 82.);
        let z = 51. + if i % 2 == 0 { 4.8 } else { -4.8 };
        garden(m, vec3(x, 0., z), 6, g.range(0.81, 1.67), true, g);
    }
    for i in 0..7 {
        garden(
            m,
            vec3(39., 0., 51.) + ray(i as f32 * GOLD) * 6.9,
            8,
            1.48,
            true,
            g,
        );
    }
}

// Flat, branching gorgonians grow across the current and frame the
// swim lanes. Forked side branches and occasional bridges form the lace.
fn fan(m: &mut Mesh, p: Vec3, axis: Vec3, width: Vec3, c: Vec3, tip: Vec3, lit: bool, g: &mut Rng) {
    let h = axis.length();
    let normal = axis.cross(width).normalize_or_zero();
    let trunk = g.range(0.12, 0.24);
    let natural = lit && world::active().generator >= 3;
    let live = if lit && !natural { LIGHT } else { CORAL };
    let start = m.vtx.len();
    let heart = p + axis * trunk;
    twig(
        m,
        p - axis * 0.085,
        heart,
        h * 0.042,
        h * 0.023,
        c * 0.49,
        c,
        CORAL,
    );
    let mut prev = [heart; 5];
    for j in 0..11 {
        let t = (j as f32 - 5.) * 0.2;
        let len = 0.92 - 0.38 * t * t + g.sym() * 0.08;
        let bend = normal * h * (0.1 * (t * 4.).sin() + g.sym() * 0.075);
        let branch = |s: f32| {
            heart + (axis * (len - trunk) + bend) * s + width * t * (1.3 * s - 0.3 * s * s)
        };
        let mut q = heart;
        for k in 1..=5 {
            let f = k as f32 * 0.2;
            let end = branch(f) + width * g.sym() * 0.023;
            let pigment = c.lerp(tip, f.powi(3) * 0.84);
            let r = (0.017 - 0.009 * f) * h;
            twig(
                m,
                q,
                end,
                r,
                r * 0.73,
                c.lerp(pigment, 0.45),
                pigment,
                CORAL,
            );
            if k > 1 && j > 0 && g.chance(0.44) {
                twig(m, q, prev[k - 1], r * 0.52, r * 0.44, c, pigment, CORAL);
            }
            if k > 1 {
                let side = if (j + k) % 2 == 0 { -1. } else { 1. };
                let sprig =
                    end + width * side * g.range(0.062, 0.176) + axis * g.range(0.043, 0.179);
                if natural {
                    let root = q.lerp(end, 0.46);
                    let curl = normal * g.sym() * h * 0.057 + width * side * 0.043;
                    let base = c.lerp(pigment, 0.49);
                    let glow = g.range(0.51, 0.91);
                    let s = m.vtx.len();
                    pipe(m, 5, CORAL, 6, |t| {
                        let arc = root.lerp(sprig, t) + curl * (t * (1. - t) * 3.);
                        (
                            arc,
                            r * (0.72 - 0.36 * t + 0.18 * t.powi(6)),
                            base.lerp(tip, t * t),
                            0.79 + t * 0.21,
                        )
                    });
                    for v in &mut m.vtx[s..] {
                        let along =
                            (Vec3::from(v.p) - root).length() / root.distance(sprig).max(0.001);
                        v.motion[3] = glow * along.clamp(0., 1.).powi(6);
                    }
                } else {
                    twig(
                        m,
                        q.lerp(end, 0.46),
                        sprig,
                        r * 0.67,
                        r * 0.42,
                        pigment,
                        tip,
                        live,
                    );
                }
            }
            q = end;
            prev[k - 1] = q;
        }
    }
    if natural || world::active().generator >= 5 {
        let reach = (0.18 * h).min(0.28);
        for v in &mut m.vtx[start..] {
            let t = ((Vec3::from(v.p) - p).dot(axis) / (h * h).max(0.0001)).clamp(0., 1.);
            let glow = if natural {
                v.motion[3].max(0.35 * t)
            } else {
                0.
            };
            v.mat = colonies::tissue(2);
            v.motion = [reach * t * t, p.x * 0.41 + p.z * 0.24, 0.79, glow];
        }
    }
}

fn shoulder(m: &mut Mesh, g: &mut Rng) {
    for (x, z, scale) in [
        (-4.3, 47.6, 1.87f32),
        (4.5, 47.8, 1.71),
        (-5.6, 43., 1.5),
        (6.9, 45., 1.98),
        (-3.67, 49., 2.01),
        (8.4, 49., 2.37),
        (-8.1, 51.7, 2.56),
        (3.3, 44., 1.28),
        (1.8, 40., 0.97),
        (-1.52, 39., 0.74),
        (2.1, 50.9, 1.21),
        (-2.7, 52., 1.48),
    ] {
        let p = root(x, z);
        let h = scale.min((-p.y - 0.38) * 0.92);
        if h <= 0.3 {
            continue;
        }
        let hue = rgb([0xce4226, 0xc1285b, 0xe2792f, 0x8d3070][g.below(4)]);
        let tip = rgb([0xffc264, 0xff806c, 0xffefaa][g.below(3)]);
        let axis = (Y + ray(TAU * g.f32()) * 0.2) * h;
        let width = ray(g.sym() * 0.86) * h * g.range(0.56, 0.85);
        fan(m, p, axis, width, hue, tip, false, g);
        for _ in 0..7 {
            let q = p + ray(g.f32() * TAU) * h * g.range(0.09, 0.52);
            let r = root(q.x, q.z);
            let tint = rgb([0x7e8765, 0x617f69, 0x8e665d, 0x906557, 0x886068][g.below(5)]);
            let s = h * g.range(0.18, 0.36);
            let side = ray(g.f32() * TAU);
            pipe(m, 7, CORAL, 4, |t| {
                (
                    r + Y * s * (t - 0.36) + side * s * t * 0.18,
                    s * (0.32 + 0.64 * (t * PI).sin()),
                    tint.lerp(hue, 0.23 * t),
                    0.53 + t * 0.39,
                )
            });
            grass(m, r + Y * s * 0.27, h * g.range(0.31, 0.72), g);
        }
    }
}

fn grotto(m: &mut Mesh, g: &mut Rng) {
    // Find the actual wall at each desired depth, from the swimmer's side
    // of the descending shelf. This works through the roof of the tunnel.
    let modern = world::active().generator > 1;
    for i in 0..if modern { 148 } else { 74 } {
        reset(g, 8, 39., 51., i);
        let shaft = i % 74 < 29;
        let x = if shaft { 39. } else { g.range(47., 80.) };
        let h = if shaft {
            g.range(-41., -11.)
        } else {
            g.range(-42., -27.4)
        };
        let outward = if shaft {
            ray(g.range(FRAC_PI_2, PI + FRAC_PI_2))
        } else if i % 2 == 0 {
            Vec3::Z
        } else {
            -Vec3::Z
        };
        let center = vec3(x, h, 51.);
        let mut lo = 0.;
        let mut hi = 19.;
        for _ in 0..13 {
            let dist = (lo + hi) * 0.5;
            let q = center + outward * dist;
            if terrain::floor(q.x, q.z) < h {
                lo = dist;
            } else {
                hi = dist;
            }
        }
        if lo < 5.4 || hi > 18.7 {
            continue;
        }
        let p = center + outward * hi;
        let s = g.range(0.63, 1.92);
        if modern && (i % 3 == 0 || i == 47 || i == 22) {
            colonies::wall(m, p, outward, s, g);
            continue;
        }
        let tip = rgb([0x2bf8ef, 0x37bffd, 0xdf7fff, 0x69f7b3, 0xfe81a5][g.below(5)]);
        let c = rgb(0x162251).lerp(tip, 0.31);
        if g.chance(0.49) {
            let axis = (Y * 0.87 - outward) * s;
            let width = (Y * 0.65 + outward * 0.42 + Vec3::X * g.sym() * 0.49) * s;
            fan(m, p, axis, width, c, tip, true, g);
        } else {
            for j in 0..4 {
                let r = s * (1. - 0.154 * j as f32);
                let b = p + Y * (j as f32 - 1.5) * s * 0.38;
                plate(m, b - outward * r * 0.26, r, c, tip, g.f32() * TAU, true);
            }
        }
    }
}

// A shallow arm conforms to each sampled patch of sand rather than
// intersecting a tilted patch or balancing the whole star on its belly.
fn starfish(m: &mut Mesh, p: Vec3, r: f32, hue: Vec3, g: &mut Rng) {
    let phase = g.f32() * TAU;
    let cream = rgb(0xffdd90);
    let spine = hue.lerp(cream, 0.57);
    let normal = vec3(
        p.y - terrain::rock_top(p.x + 0.12, p.z),
        0.12,
        p.y - terrain::rock_top(p.x, p.z + 0.12),
    )
    .normalize();
    if normal.y < 0.82 {
        return;
    }
    let snap = |offset: Vec3| {
        let v = p + offset * r;
        root(v.x, v.z)
    };
    pipe(m, 13, SHELL, 5, |t| {
        (
            p + normal * r * (0.19 * t - 0.024),
            r * (0.034 + 0.231 * (1. - t * t).sqrt()),
            hue.lerp(spine, t * t * 0.55),
            0.52 + 0.45 * t,
        )
    });
    for arm in 0..5 {
        let theta = phase + TAU * arm as f32 / 5.;
        let d = ray(theta);
        let side = ray(theta + FRAC_PI_2);
        let bend = g.sym() * 0.13;
        let length = g.range(0.87, 1.04);
        let mut studs = [(Vec3::ZERO, 0.); 8];
        for j in 0..=10 {
            let t = j as f32 * 0.1;
            let center = d * (0.064 + t * length * 0.95) + side * bend * (t * PI).sin();
            let reach = (1. - t).powf(0.64);
            let height = 0.019 + 0.13 * reach;
            let width = 0.009 + 0.174 * reach;
            let top = snap(center) + Y * height * r;
            for k in 0..=8 {
                let angle = PI * (k as f32 / 8. - 0.5);
                let n = (normal * angle.cos() + side * angle.sin()).normalize();
                let q = snap(center + side * width * angle.sin())
                    + Y * (height * angle.cos() - 0.005) * r;
                let dot = if k == 4 && j % 2 == 0 {
                    0.48
                } else if k == 1 || k == 7 {
                    0.35
                } else {
                    0.
                };
                let c = hue.lerp(cream, dot);
                let ix = m.v(q, n, c, SHELL, 0.57 + 0.43 * angle.cos());
                if k > 0 && j > 0 {
                    stitch(m, ix, 9);
                }
            }
            // Individual raised ivory ossicles along the dorsal ridge.
            if j > 1 && j < 10 {
                let s = r * (0.012 + 0.027 * reach);
                studs[j - 2] = (top, s);
            }
        }
        // Keep the arm's rows contiguous until all faces are joined.
        for (top, s) in studs {
            let point = top + Y * s * 0.72;
            twig(m, top - Y * s * 0.35, point, s, s * 0.48, hue, cream, SHELL);
        }
    }
}

fn wrack(m: &mut Mesh, g: &mut Rng) {
    for (x, z, r, hue) in [
        (0.72, 52.52, 0.32, 0xef4f24),
        (-0.38, 51.8, 0.24, 0xe6962a),
        (0.34, 48.89, 0.38, 0xf4561e),
        (-1.38, 47.73, 0.23, 0xe88229),
        (-0.65, 43.73, 0.41, 0xf3672b),
        (1.41, 42.38, 0.26, 0xd82c38),
        (-3.16, 37.71, 0.29, 0xda562b),
        (1.88, 35.48, 0.33, 0xf3432c),
        (-14.67, 36.03, 0.31, 0x9238a1),
        (11.6, 35.82, 0.36, 0xe44a2d),
        (-47.42, 39.34, 0.32, 0xbd367a),
        (-49.54, 35.22, 0.48, 0xf04827),
    ] {
        let p = root(x, z);
        reset(g, 9, x, z, 0);
        let start = (m.vtx.len(), m.idx.len());
        starfish(m, p, r, rgb(hue), g);
        // Each arm conforms to the actual reef. Across a boulder edge the
        // projected heights can jump by metres. Drop the whole specimen
        // if any of its vertices would span that discontinuity. Keep the
        // original random stream for the surrounding shell drifts.
        if world::active().generator >= 3
            && (p.y > -0.18
                || m.vtx[start.0..]
                    .iter()
                    .any(|v| (p.y - v.p[1]).abs() > 0.54 * r || v.p[1] > -0.06))
        {
            m.vtx.truncate(start.0);
            m.idx.truncate(start.1);
        }
        for j in 0..7 {
            let a = j as f32 * GOLD + g.sym() * 0.4;
            let q = p + ray(a) * r * g.range(1.4, 3.4);
            scallop(m, root(q.x, q.z), g.range(0.083, 0.223), TAU * g.f32(), g);
        }
    }
    for i in 0..73 {
        reset(g, 10, 0., 31., i);
        let p = root(g.range(-22., 18.), g.range(27.5, 36.));
        if p.y > 0.62 || p.y < -1.6 {
            continue;
        }
        scallop(m, p, g.range(0.112, 0.26), TAU * g.f32(), g);
    }
}

// In the deeper runs a few tall bull kelps reach the light. Each blade
// creases and curls away from the pneumatocyst, with lighter folded edges.
fn bull_kelp(m: &mut Mesh, g: &mut Rng) {
    let modern = world::active().generator > 1;
    for (x, z) in [
        (-42.7, 38.9),
        (-47.7, 40.),
        (-51.7, 34.2),
        (-55.4, 32.6),
        (-49.1, 30.4),
        (-52.8, 23.7),
        (-60.2, 29.),
        (-43.3, 32.1),
        (-44., 24.6),
        (-56., 20.),
    ] {
        for i in 0..3 {
            reset(g, 11, x, z, i);
            let p = root(x + g.sym() * 1.04, z + g.sym() * 1.22);
            if p.y > -3. {
                continue;
            }
            let phase = g.f32() * TAU;
            let bend = ray(phase);
            let h = (-p.y - 0.8) * g.range(0.72, 1.);
            let trail = |t: f32| {
                p + Y * (h * t - 0.15)
                    + Vec3::X * h * t * 0.1
                    + bend * ((t * 6.4 + phase).sin() - phase.sin()) * 0.54
            };
            let c = rgb([0x99ab40, 0x89a634, 0xb58329, 0x7ab055, 0x439574][g.below(5)]);
            let first = m.vtx.len();
            let blade_color = c.lerp(rgb(0xfad862), 0.52);
            pipe(
                m,
                if modern { 9 } else { 5 },
                KELP,
                if modern { 28 } else { 14 },
                |t| {
                    (
                        trail(t),
                        0.027 + 0.041 * t * t * t,
                        c * (0.38 + t * 0.59),
                        0.58 * t,
                    )
                },
            );
            let crown = trail(1.);
            pipe(
                m,
                if modern { 12 } else { 7 },
                KELP,
                if modern { 11 } else { 6 },
                |t| {
                    (
                        crown + Y * (t - 0.6) * 0.31,
                        0.054 + 0.084 * (t * PI).sin(),
                        c.lerp(blade_color, t),
                        0.58,
                    )
                },
            );
            for j in 0..11 {
                let theta = phase + j as f32 * GOLD;
                let d = ray(theta);
                let side = ray(theta + FRAC_PI_2);
                let width = g.range(0.098, 0.205);
                let reach = g.range(0.97, 2.1);
                let drop = g.range(0.12, 0.88);
                let foot = crown + Y * 0.063;
                if modern {
                    let along = d * 0.72 + Vec3::X * 0.51 - Y * drop;
                    let roll = Y * (1.26 + drop) - Vec3::X * 0.21;
                    ribbon(
                        m,
                        foot,
                        along * reach,
                        roll * reach,
                        side * width,
                        theta,
                        c * 0.79,
                        c.lerp(blade_color, 0.59),
                        0.58,
                        0.41,
                        23,
                    );
                    continue;
                }
                for k in 0..=8 {
                    let t = k as f32 / 8.;
                    let center = foot
                        + reach
                            * (d * (0.78 * t)
                                + Vec3::X * t * t * 0.37
                                + side * t * 0.093 * (t * 8.1 + theta).sin()
                                + Y * t * (1.15 * (1. - t) - drop * t));
                    let breadth = width * (0.16 * (1. - t) + 0.034 + (PI * t).sin().max(0.));
                    let n = (Y + d * (1.42 * t - 0.65)).normalize();
                    for i in 0..3 {
                        let sign = i as f32 - 1.;
                        let wave = (t * 19.8 + phase + sign * 0.8).sin();
                        let pos = center
                            + breadth * (side * sign + Y * (wave * 0.49 - 0.38) * sign.abs());
                        let color = if i == 1 {
                            c.lerp(blade_color, 0.12 + t * 0.41)
                        } else {
                            c * (0.81 + 0.12 * wave)
                        };
                        let ix = m.v(
                            pos,
                            (n + side * (sign * 0.54 + wave * 0.29)).normalize(),
                            color,
                            KELP,
                            0.58 + t * 0.41,
                        );
                        if i > 0 && k > 0 {
                            stitch(m, ix, 3);
                        }
                    }
                }
            }
            super::salvage::kelp(m, p, [trail(0.5), crown], 1.25, first);
        }
    }
}

// Windbreaks on the high rim give way to low ferns along the sand ramps.
// Leave the processional way, the plunge pool and both channel axes open.

// Climbing figs and small shade-loving plants use the real stone crowns.
// The step below an overhanging block tells us which way to drape a stem.
fn wall_gardens(m: &mut Mesh, isle: atoll::Island) {
    let mut g = Rng::new(world::key(isle.seed, 0x46494753, 0, 0, isle.id as u64));
    let with_trails = world::active().generator >= 7;
    for i in 0..1040 {
        let (u, v, probe) = if i < 615 {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            (g.sym() * 14., (31. + g.sym() * 11.) * sign, isle.b * sign)
        } else {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let dir = if i % 4 < 2 { sign } else { -sign };
            let u = if dir == sign {
                (isle.rim + g.sym() * 2.2) * sign
            } else {
                (18.5 + g.sym() * 2.2) * sign
            };
            (u, isle.stream(u) + g.sym() * 7., isle.a * dir)
        };
        if u.abs() < 1.65 && i < 615 {
            continue;
        }
        if with_trails && super::upland::sample(isle, u, v).trail > 0.03 {
            continue;
        }
        let q = isle.point(u, v, 0.);
        let (p, n) = terrain::bed_contact(q.x, q.z);
        if p.y < 0.86 || n.y < 0.44 {
            continue;
        }
        let dist = g.range(0.12, 0.79);
        let test = p + probe * dist;
        let gap = p.y - terrain::rock_top(test.x, test.z);
        if gap > 1.22 && p.y > 2.9 {
            let outer = test + probe * 0.16;
            let top = p - Y * 0.065;
            let d = (outer - top).normalize_or_zero();
            let base = rgb(0x32502c);
            twig(m, top, outer, 0.043, 0.024, base, base, BARK);
            let height = g.range(0.78, 3.25).min(gap - 0.19);
            let len = (height * 7.).ceil() as i32;
            let across = d.cross(Y).normalize_or_zero();
            let mut last = outer;
            for k in 1..=len {
                let t = k as f32 / len as f32;
                let a = outer - Y * height * t + across * (t * 4.1).sin() * 0.11 + probe * 0.07 * t;
                twig(
                    m,
                    last,
                    a,
                    0.023 - 0.013 * t,
                    0.019 - 0.012 * t,
                    base,
                    base,
                    BARK,
                );
                let dir = across * if k % 2 == 1 { -1. } else { 1. };
                let tint = rgb([0x579b34, 0xacc73f, 0x308447, 0x6ab747][g.below(4)]);
                blade(
                    m,
                    a,
                    (dir * 0.18 - Y * 0.21 + probe * 0.06) * (1.29 - t * 0.55),
                    Y * 0.14,
                    (dir + Y * 0.72) * 0.081,
                    base,
                    tint,
                    LEAF,
                    0.,
                    0.14,
                    4,
                );
                last = a;
            }
            tuft(m, p, g.range(0.34, 0.78), &mut g);
        } else if u.abs() > 2.4 && g.chance(if u.abs() > 8. { 0.71 } else { 0.35 }) {
            let size = if p.y > 4.5 || u.abs() < 7. {
                g.range(0.17, 0.61)
            } else {
                g.range(0.35, 1.18)
            };
            tuft(m, p - Y * 0.068, size, &mut g);
        }
    }
}

fn island_groves(m: &mut Mesh) {
    let spec = world::active();
    for isle in atoll::islands(spec.seed) {
        let mut rng = Rng::new(world::key(
            spec.seed,
            0x52494d47415244,
            isle.id as i32,
            0,
            0,
        ));
        let wall_start = m.vtx.len();
        wall_gardens(m, isle);
        if spec.generator >= 7 {
            // Both climbing fig twigs and their leaves bend out of the way.
            // Wall gardens contain no solid trunks or masonry.
            for v in &mut m.vtx[wall_start..] {
                if v.mat == BARK {
                    v.mat = LEAF;
                    v.aux = 0.042;
                }
                if v.mat == LEAF {
                    v.motion = [0.71, v.aux, 1., -7.];
                }
            }
        }
        let mut trunks: Vec<Vec3> = Vec::new();
        for _ in 0..if spec.generator >= 7 { 0 } else { 108 } {
            let angle = TAU * rng.f32();
            let dist = rng.range(19., 57.);
            let (u, v) = (angle.cos() * dist, angle.sin() * dist);
            if u.abs() < 4. || (u.abs() < 11. && (v.abs() - 31.).abs() < 11.) {
                continue;
            }
            let center = isle.point(u, v, 0.);
            for j in 0..8 {
                let q = center + ray(rng.f32() * TAU) * rng.range(0.35, 5.7);
                let (u, v) = isle.local(q);
                if u.abs() < 3.5 || (u.abs() < 11. && (v.abs() - 31.).abs() < 10.) {
                    continue;
                }
                let (p, n) = terrain::bed_contact(q.x, q.z);
                if p.y < 0.55 || n.y < 0.55 {
                    continue;
                }
                if j < 2
                    && trunks.len() < 61
                    && n.y > 0.67
                    && trunks.iter().all(|root| root.distance_squared(p) > 10.)
                {
                    let lean = (n.with_y(0.) + ray(rng.f32() * TAU) * 0.46).normalize_or_zero()
                        * rng.range(0.11, 0.34);
                    let h = rng.range(5.6, 11.6);
                    let start = m.vtx.len();
                    palm(m, p, h, lean, &mut rng);
                    if m.vtx.len() > start {
                        trunks.push(p);
                        for k in 0..8 {
                            let t = k as f32 * 0.34 / h;
                            m.block(p + Y * (t * h) + lean * h * (1.1 * t * t - 0.1 * t), 0.18);
                        }
                    }
                } else {
                    tuft(m, p - Y * 0.11, rng.range(0.49, 1.82), &mut rng);
                }
            }
        }
        for side in [-1., 1.] {
            for i in 0..32 {
                let u = side * (18. + i as f32 * 1.21);
                let sign = if rng.chance(0.5) { 1. } else { -1. };
                let v = isle.stream(u) + sign * (isle.width(u) - rng.range(0.3, 1.6));
                let q = isle.point(u, v, 0.);
                let p = q.with_y(terrain::floor(q.x, q.z) - 0.12);
                if p.y > -2.1 {
                    continue;
                }
                let s = rng.range(0.54, 1.54);
                let col = if side < 0. {
                    (0x6232a1, 0xaa97ff)
                } else {
                    (0x0c7572, 0x55ffe3)
                };
                if i % 3 == 0 {
                    antlers(m, p, s, rgb(col.0), rgb(col.1), true, &mut rng)
                } else {
                    stack(m, p, s, rgb(col.0), rgb(col.1), true, &mut rng)
                }
            }
        }
    }
}

pub(super) fn understory(m: &mut Mesh) {
    let spec = world::active();
    if spec.generator >= 10 {
        caves::populate(m, spec);
        terrestrial::verges(m, spec);
        if spec.generator >= 11 { scans::add(m, spec); }
    }
}
pub fn build(m: &mut Mesh) {
    if world::active().generator >= 7 {
        terrestrial::generate(m, world::active());
        if world::active().generator >= 9 {
            wayside::add(m, world::active());
        }
    }
    if world::active().generator >= 6 {
        island_groves(m);
    }
    const SEED: u64 = 0xc08a_7510_9a4e_6723;
    let mut g = Rng::new(SEED);
    // Independent random streams keep the dive stable when placement
    // tests reject a tree, a new boulder covers a shell, and so on.
    let mut habitat = || Rng::new(g.next_u64());
    western_shelf(m, &mut habitat());
    tide_line(m, &mut habitat());
    if world::active().generator == 1 {
        reef(m, &mut Rng::new(habitat().next_u64() ^ 3));
        shoulder(m, &mut habitat());
    } else {
        colonies::islands(m);
    }
    grotto(m, &mut habitat());
    let canopy_start = m.vtx.len();
    canopy(m, &mut Rng::new(SEED));
    if world::active().generator >= 7 {
        // Apply the same walking rule to the original island understorey.
        // Keep old palm trunks, pandanus roots and woody branches solid.
        for v in &mut m.vtx[canopy_start..] {
            if v.mat == LEAF && v.motion[3] == 0. {
                v.motion = [0.71, v.aux, 2., -7.];
            }
        }
    }
    wrack(m, &mut habitat());
    bull_kelp(m, &mut habitat());
    if world::active().generator >= 3 {
        colonies::regional(m);
    }
}
