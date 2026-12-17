//! The side rooms grow from the same survey as the limestone shell.
//! All details stay out of the main aisle. Use actual ground samples
//! and the first rock overhead on either side of the skylight.
use super::super::wayside::slab;
use super::*;
use crate::island::karst;

fn foot(p: Vec3) -> Option<Vec3> {
    let y = terrain::floor(p.x, p.z);
    if !(1.2..3.29).contains(&y) {
        return None;
    }
    Some(p.with_y(y))
}

// Multiple fluted shafts coalesce into an hourglass. The waist and
// clustered ledges follow a common curve from bed to ceiling.
fn pillar(m: &mut Mesh, p: Vec3, h: f32, width: f32, g: &mut Rng) {
    let phase = TAU * g.f32();
    let lean = ray(phase);
    let center = |t: f32| p + Y * (t * (h + 0.54) - 0.27) + lean * (PI * t).sin() * 0.37;
    for i in 0..9 {
        let d = ray(i as f32 * GOLD + phase);
        let r = width * g.range(0.145, 0.39);
        let offset = if i == 0 {
            0.
        } else {
            g.range(0.18, 0.52) * width
        };
        let n = m.vtx.len();
        let stain = rgb(0xdab888).lerp(rgb(0x64513d), g.f32());
        pipe(m, 10, CALCITE, 22, |t| {
            let rim = (2. * t - 1.).powi(6);
            let wave = (t * 37. + i as f32).cos();
            let stone = stain.lerp(rgb(0x55723c), 0.74 * (1. - t).powi(4));
            (
                center(t) + d * offset * (1. + rim),
                r * (0.85 + rim * 1.97 + 0.13 * wave),
                stone * (0.93 + 0.12 * wave),
                0.85,
            )
        });
        if i == 0 {
            for v in &mut m.vtx[n..] {
                v.col = rgb(0xb49974).into();
            }
        }
    }
    for i in 0..12 {
        let d = ray(GOLD * i as f32 + phase);
        let t = g.range(0.11, 0.92);
        let q = center(t) + d * 0.37 * width;
        let l = g.range(0.29, 1.1);
        for j in 0..5 {
            let branch = ray(GOLD * j as f32) * 0.28 + d;
            blade(
                m,
                q,
                (branch + Y * 0.39) * l,
                0.086 * l,
                rgb(0x87af48),
                -Y * l * 0.92,
                true,
            );
        }
    }
}

// Build actual crystal facets and tapered prism faces for the twin halls.
// A crystal consumes the two draws of the earlier limestone flute.
fn crystal(m: &mut Mesh, p: Vec3, h: f32, width: f32, stone: Vec3, g: &mut Rng) {
    let a = g.f32() * TAU;
    let lean = g.range(0.04, 0.19);
    let long = ray(a);
    let across = long.cross(Y);
    for j in 0..3 {
        let phi = a + j as f32 * GOLD;
        let k = if j == 0 { 1. } else { 0.28 + 0.092 * j as f32 };
        let axis = ray(phi);
        let root = p - Y * 0.117 + axis * (1. - k) * width * 0.48;
        let spine = Y * (h * k) + axis * (lean * k + (1. - k) * width * 0.72);
        let waist = 0.72 + 0.079 * (phi * 2.).sin();
        let point = |t: f32, r: f32, side: usize| {
            let theta = phi + TAU * (side % 6) as f32 / 6.;
            let q = long * theta.cos() + across * theta.sin() * 0.79;
            let bevel = 0.096 * r * (t * 1.8).min(1.) * (phi + 2. * theta).cos();
            root + spine * (t + bevel) + q * r * width * k.sqrt()
        };
        for i in 0..6 {
            let strand = (1.38 * i as f32 + phi).cos();
            let pigment = stone.lerp(rgb(0xb258d9), 0.25 + 0.21 * strand);
            let rings = [(0., 0.76), (waist, 0.54), (1., 0.)];
            for l in 0..2 {
                let (t, r) = rings[l];
                let (t1, r1) = rings[l + 1];
                let foot = point(t, r, i);
                let wing = point(t, r, i + 1);
                let tip = point(t1, r1, i);
                let normal = (tip - foot).cross(wing - foot).normalize_or(axis);
                let low = if l == 0 { pigment * 0.41 } else { pigment };
                let high = if l == 0 {
                    pigment
                } else {
                    pigment.lerp(rgb(0xbdeeff), 0.76)
                };
                let idx = m.v(foot, normal, low, 63., 0.46 + 0.46 * t);
                m.v(wing, normal, low, 63., 0.46 + 0.46 * t);
                if l == 0 {
                    m.v(point(t1, r1, i + 1), normal, high, 63., 0.91);
                    m.v(tip, normal, high, 63., 0.91);
                    m.quad(idx, idx + 1, idx + 2, idx + 3);
                } else {
                    m.v(tip, normal, high, 63., 1.);
                    m.tri(idx, idx + 1, idx + 2);
                }
            }
        }
    }
}

fn braid(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    let phase = TAU * g.f32();
    for i in 0..11 {
        let a = phase + i as f32 * GOLD;
        let spread = g.range(0.23, 0.69);
        let point = |t: f32| {
            let bend = ray(a + t * 6.2 + 0.51 * (t * 12.).cos());
            p + Y * ((h + 0.61) * t - 0.26) + bend * spread * (0.61 + (2. * t - 1.).powi(4))
        };
        pipe(m, 8, ROOT, 25, |t| {
            let colour = rgb(0x5e422b).lerp(rgb(0x677f31), 0.51 + 0.38 * (11. * t + a).cos());
            (point(t), spread * (0.27 + 0.36 * t.powi(5)), colour, 0.79)
        });
        if i % 2 == 0 {
            let p = point(g.range(0.55, 0.94));
            roots(m, p, h * g.range(0.24, 0.47), false, g);
        }
    }
}

// Fan-shaped beds fill the flank, leaving the route from the sanctuary
// into the new gallery and both forks of a through route free.
fn cluster(m: &mut Mesh, p: Vec3, h: f32, leaf: Vec3, cap: Vec3, g: &mut Rng) {
    let axis = ray(g.f32() * TAU);
    for j in 0..9 {
        let f = 1. - j as f32 * 0.088;
        let q = p + ray(j as f32 * GOLD) * (1. - f) * h * 1.33;
        let Some(q) = foot(q) else { continue };
        if (q.y - p.y).abs() > 0.34 {
            continue;
        }
        let size = f * h * g.range(0.49, 0.93);
        let thick = size * g.range(0.26, 0.71);
        let color = rgb(0x938266).lerp(leaf, g.range(0.19, 0.58));
        let start = m.vtx.len();
        slab(
            m,
            q - Y * thick * 0.49,
            axis,
            size,
            size * 0.66,
            thick,
            color,
            g,
        );
        for v in &mut m.vtx[start..] {
            v.mat = CALCITE;
        }
        if j == 2 || j == 5 || j == 8 {
            let first = m.vtx.len();
            cup(m, q - Y * 0.042, h * g.range(0.26, 0.68), cap, false, g);
            m.plant_range(q, first);
        }
    }
    let phase = g.f32() * TAU;
    for i in 0..12 {
        let d = ray(i as f32 * GOLD + phase);
        let l = g.range(0.32, 1.17) * h;
        let Some(q) = foot(p + d * h * 0.43) else {
            continue;
        };
        let green = leaf.lerp(rgb(0xb9bd64), g.f32() * 0.37);
        let first = m.vtx.len();
        blade(
            m,
            q - Y * 0.037,
            (Y + d * 0.84) * l,
            l * 0.164,
            green,
            -Y * l * g.range(0.29, 0.96),
            i % 2 == 0,
        );
        m.plant_range(q, first);
    }
}

pub(super) fn populate(mesh: &mut Mesh, isle: atoll::Island) {
    let mut g = Rng::new(world::key(
        isle.seed,
        0x4348414d424552,
        isle.id as i32,
        0,
        0,
    ));
    let profile = isle.cave & 7;
    let (x, z) = karst::transept(isle);
    let aisle = karst::axis(isle, z);
    let (leaf, cap) = match profile {
        1 => (0x649a36, 0xff9e42),
        2 => (0x419467, 0x84decd),
        3 => (0x60868c, 0xbda4fa),
        4 => (0x80a542, 0xe4cb7c),
        _ => (0x3f793a, 0xf4854d),
    };
    let (leaf, cap) = (rgb(leaf), rgb(cap));
    // Groups of taller features sit in the coves around the opening.
    for side in [-1., 1.] {
        let dir = (x - aisle).signum();
        for i in 0..3 {
            let along = [-2.68, 2.57, -3.54][i] * dir;
            let cross = side * [3.29, 2.41, 2.16][i];
            let spot = isle.point(x + along, z + cross, 0.);
            let Some(p) = foot(spot) else { continue };
            let roof = terrain::soffit(p).map(|y| y - p.y).filter(|h| *h > 3.5);
            match profile {
                1 => {
                    // A terraced forest of pleated ochre bells.
                    for j in 0..8 {
                        let f = 1. - j as f32 * 0.102;
                        let u = p + ray(j as f32 * GOLD) * (1. - f) * 1.32;
                        let Some(q) = foot(u) else { continue };
                        let size = f * g.range(1.46, 2.76);
                        // Hanging gills belong to this cap. Keep each plant
                        // reversible without touching its neighbours or substrate.
                        let first = mesh.vtx.len();
                        cup(
                            mesh,
                            q - Y * 0.074,
                            size,
                            cap * (0.64 + 0.51 * f),
                            false,
                            &mut g,
                        );
                        if j == 0 {
                            roots(mesh, q + Y * size * 0.72, size * 0.54, false, &mut g);
                        }
                        mesh.plant_range(q, first);
                    }
                }
                2 | 3 => {
                    // The river scours pale calcite fins. The paired
                    // hollows have violet crystal palisades in their place.
                    for j in 0..17 {
                        let f = 1. - j as f32 * 0.048;
                        let d = ray(j as f32 * GOLD);
                        let Some(q) = foot(p + (1. - f) * d * 1.62) else {
                            continue;
                        };
                        let h = f * g.range(1.41, 3.57);
                        let size = 0.37 * f + 0.12;
                        let stone = if profile == 2 {
                            rgb(0xdad1a3)
                        } else {
                            rgb(0x8490dc)
                        };
                        if profile == 3 {
                            crystal(mesh, q, h, size, stone, &mut g);
                        } else {
                            flute(mesh, q, h, size, false, stone, &mut g);
                        }
                    }
                }
                4 => {
                    if let Some(h) = roof {
                        pillar(mesh, p, h, if i == 2 { 0.48 } else { 0.88 }, &mut g);
                    }
                }
                _ => {
                    if let Some(h) = roof {
                        braid(mesh, p, h, &mut g);
                    }
                }
            }
            cluster(mesh, p, g.range(0.83, 1.3), leaf, cap, &mut g);
        }
    }
    // Hang vines off the actual rim, including the long side of the split.
    for j in 0..29 {
        let a = j as f32 * GOLD + isle.phase;
        let s = g.range(2.34, 4.71);
        let Some(p) = foot(isle.point(x + s * a.cos(), z + s * a.sin(), 0.)) else {
            continue;
        };
        let Some(y) = terrain::soffit(p) else {
            continue;
        };
        if y - p.y < 4.2 {
            continue;
        }
        let h = (y - p.y - 2.63) * g.range(0.36, 1.);
        roots(mesh, p.with_y(y + 0.12), h, false, &mut g);
    }
    // Gravel, small ferns and clusters of caps along the approaches.
    for j in 0..37 {
        let t = g.range(0.28, 1.4);
        let u = aisle + (x - aisle) * t;
        let v = z + if j % 2 == 0 { 1. } else { -1. } * g.range(1.2, 3.35);
        if (u - x).abs() < 1.32 {
            continue;
        }
        let Some(p) = foot(isle.point(u, v, 0.)) else {
            continue;
        };
        let size = g.range(0.29, 1.18);
        cluster(mesh, p, size, leaf, cap, &mut g);
    }
}
