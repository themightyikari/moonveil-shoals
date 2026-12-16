//! The same indexed triangles feed color, motion, previews and ray queries.
//! Relief stays close to the shared root heights by the garden and diverges
//! across the open shelf. Switching reefs selects an existing index range.
use super::*;
use crate::scene::{court_mix, Reef};
use std::ops::Range;
mod ground;
pub(super) use ground::Ground;

const COLS: usize = 365;
// Preserve the original tight grid under the shore resident and carry
// the positive-Z half out beyond the far curtain of water.
const EXTRA: usize = 2850;
const ROWS: usize = 590 + EXTRA;
pub const SURFACE: u32 = ((COLS - 1) * (ROWS - 1) * 6) as u32;

// Resolve the actual triangle under a prop, including the jitter and coarse
// distant triangulation. Paint soft occlusion into this reef only at load.
#[derive(Clone, Copy)]
pub(super) struct Bed {
    vertex: usize,
    index: usize,
}
impl Bed {
    pub(super) fn anchor(self, mb: &mut Mb, x: f32, z: f32, r: f32) -> (Vec3, Vec3) {
        let grid = &mut mb.verts[self.vertex..self.vertex + COLS * ROWS];
        let j = (0..ROWS)
            .find(|&j| grid[j * COLS].pos[2] >= z)
            .unwrap_or(ROWS - 1);
        let i = grid[j * COLS..(j + 1) * COLS].partition_point(|v| v.pos[0] < x);
        let mut hit = None;
        // A row or column can move by up to 15% of the nominal stride.
        for row in j.saturating_sub(2)..=(j + 1).min(ROWS - 2) {
            for col in i.saturating_sub(2)..=(i + 1).min(COLS - 2) {
                let k = self.index + 6 * (row * (COLS - 1) + col);
                for tri in mb.idx[k..k + 6].chunks_exact(3) {
                    let point = |a: usize| Vec3::from(grid[tri[a] as usize - self.vertex].pos);
                    let a = point(0);
                    let b = point(1) - a;
                    let c = point(2) - a;
                    let d = Vec3::new(x, 0., z) - a;
                    let n = b.cross(c);
                    let u = d.cross(c).y / n.y;
                    let v = b.cross(d).y / n.y;
                    if u.min(v) >= -0.00001 && u + v <= 1.00001 {
                        hit = Some((a + b * u + c * v, n.normalize()));
                    }
                }
            }
        }
        if r > 0.065 {
            let kernel = 0.06 + 1.6 * r;
            let extent = (kernel / 0.078).ceil() as usize + 1;
            for row in j.saturating_sub(extent)..=(j + extent).min(ROWS - 1) {
                for col in i.saturating_sub(extent)..=(i + extent).min(COLS - 1) {
                    let p = &mut grid[row * COLS + col];
                    let d2 = (p.pos[0] - x).powi(2) + (p.pos[2] - z).powi(2);
                    if d2 < kernel * kernel {
                        let occlusion =
                            0.67 * (r * 5.).min(1.) * (1. - d2 / (kernel * kernel)).powi(2);
                        p.sway[1] = p.sway[1].max(occlusion);
                    }
                }
            }
        }
        hit.expect("scatter must remain within the bed")
    }
}

pub(super) fn profile(reef: Reef, x: f32, z: f32, base: f32) -> f32 {
    let seed = 703 + 71 * reef as u32;
    let shelf = smoothstep(12., 29., -z);
    let a = fbm2(x * 0.091 + z * 0.039, z * 0.105 - x * 0.042, 3, seed) - 0.5;
    let b = fbm2(x * 0.19 - z * 0.075, z * 0.155 + x * 0.08, 3, seed + 71) - 0.5;
    let valley = (x + 1.4 * (z * 0.21).sin() + 1.8 * a).abs();
    let channel = smoothstep(12., 4., valley) * smoothstep(7., 21., -z);
    let swell = match reef {
        Reef::Lagoon => 1.14 * a + 0.48 * (z * 0.78 + x * 0.23 + 3.8 * a).sin() + 0.14 * b,
        Reef::Ember => 1.7 * a + 0.92 * b + 0.57 * (x * 0.62 + z * 0.24 + 3.6 * b).cos().abs(),
        Reef::Moonveil => 1.26 * a + 0.51 * (z * 0.59 - x * 0.37 + 3.1 * a).cos() - 0.45 * b,
        Reef::Abyss => 2.6 * a + 0.93 * b + 0.8 * smoothstep(0.1, 0.4, b),
        Reef::Pacific => 0.82 * a + 0.25 * b + 0.42 * (x * 0.47 + z * 0.42 + 2.3 * a).sin(),
        Reef::Kelp => 1.34 * a + 0.74 * b + 0.34 * (x * 0.94 - z * 0.23 + 3.4 * b).sin(),
        Reef::Ruins => 1.25 * a + 0.62 * b + 0.36 * (z * 0.94 + x * 0.31 + 2.1 * a).sin(),
    };
    let cut = match reef {
        Reef::Abyss => 4.75,
        Reef::Ember => 1.14,
        Reef::Kelp => 0.5,
        Reef::Moonveil => 0.65,
        _ => 0.0,
    };
    let (px, pz, _, size) = landmarks::origin(reef);
    let dx = x - px;
    let dz = z - pz;
    let bank = (((dx / size).powi(2) + (dz / (size * 0.73)).powi(2)).sqrt() - 1.15) * 3.4;
    let scour = (-bank * bank).exp() * (0.062 * dx - 0.028);
    // Blend waves around the landmark, splitting their crests in its wake.
    let deflect = dx * dz / (0.71 * size * size + dx * dx + dz * dz);
    let phase = reef as u32 as f32 * 0.64;
    let u = z * (6.28 + 0.94 * phase.cos())
        + x * (phase.sin() * 2.38 + 0.79)
        + a * 9.5
        + b * 2.7
        + deflect * 4.2;
    let fork = (x * 0.63 + z * 0.47 + 3.7 * a).sin();
    let v = u + 1.86 * (fork * 1.8 + 0.21 * x).sin();
    let ripples = lerp(
        u.sin() + 0.36 * (u * 2. - 1.23).sin(),
        v.sin() + 0.31 * (v * 2. - 1.35).sin(),
        smoothstep(-0.41, 0.32, fork),
    ) * (0.044 + 0.019 * (x * 0.52 - z * 0.31).sin());
    let silt = match reef {
        Reef::Pacific | Reef::Lagoon => 1.0,
        Reef::Abyss => 0.32,
        Reef::Ruins => 0.39,
        _ => 0.61,
    };
    let mut height = base + swell * (0.042 + 1.11 * shelf) - cut * channel;
    if reef == Reef::Moonveil {
        let outer =
            smoothstep(6., 24., z).max(smoothstep(11., 25., x.abs()) * smoothstep(-18., -3., z));
        let slope = smoothstep(13., 32., z);
        let cut = smoothstep(8.5, 2., (x + 2.5 * (z * 0.24).cos()).abs());
        height += (0.86 * swell + 0.35 * b) * outer + (3.8 - 1.03 * cut) * slope;
        height -= 9.0 * smoothstep(39., 61., z);
    }
    if reef == Reef::Pacific {
        let bend = x - 3.7 * (z * 0.131 + 0.83).sin() + 1.52 * (z * 0.28).sin();
        let scarp = smoothstep(1.3, 12.4, bend.abs());
        let shoal = (z * 1.25 + bend * 0.43 + 0.81 * (x * 0.37).sin()).cos();
        let undulation = 0.27 * (x * 0.58 - z * 0.24).sin() + 0.35 * (z * 0.47 + x * 0.24).cos();
        let deep = FLOOR_Y
            + 1.74 * scarp
            + 0.84 * a
            + undulation
            + 0.14 * shoal
            + 1.85 * smoothstep(19., 46., -z)
            - 4.1 * smoothstep(42., 64., -z);
        height = lerp(
            height,
            deep,
            smoothstep(9., 22., -z) * (1. - smoothstep(23., 39., x.abs())),
        );
    }
    height + scour + ripples * (1. - 0.76 * shelf) * silt
}

fn palette(reef: Reef) -> [u32; 4] {
    match reef {
        Reef::Lagoon => [0xf4d59e, 0xb5b893, 0xe7b375, 0xffefd0],
        Reef::Ember => [0x633936, 0x33292e, 0x372633, 0xbd6440],
        Reef::Moonveil => [0x8691bc, 0x51477a, 0x584583, 0x8accdb],
        Reef::Abyss => [0x293b58, 0x192039, 0x1a1b32, 0x4c7087],
        Reef::Pacific => [0xf2ded2, 0xcaa499, 0xbb7668, 0xffebd8],
        Reef::Kelp => [0x8a773d, 0x455237, 0x373932, 0xb8a55f],
        Reef::Ruins => [0xb6a479, 0x779787, 0x526963, 0xdbbc86],
    }
}

fn grid(mb: &mut Mb, reef: Reef, points: &[[f32; 3]], cols: usize) {
    let [p, q, _, _] = palette(reef);
    let start = mb.verts.len() as u32;
    for &[x, y, z] in points {
        let m = fbm2(
            0.17 * x + z * 0.056,
            0.16 * z - x * 0.058,
            3,
            927 + reef as u32,
        );
        let tint = mix3(hex(p), hex(q), smoothstep(0.20, 0.77, m));
        let limestone = mix3(hex(0xefd7a2), hex(0x7b9275), smoothstep(0.24, 0.83, m));
        let tint = mix3(tint, limestone, court_mix(z));
        // The planted shelf and clearance field follow the original relief.
        let blend = smoothstep(32., 42., -z);
        let silt = mix3(hex(0xd6bb6f), hex(0x617444), smoothstep(0.27,0.78,m));
        let tint = mix3(tint, silt, crate::scene::forest_mix(z));
        let carbonate=mix3(hex(0xfddca8),hex(0x6fa7ab),smoothstep(0.33,0.91,m));
        let tint=mix3(tint,carbonate,crate::scene::pacific_mix(z));
        let shell = mix3(hex(0xffe5b7),hex(0xb7c899),smoothstep(0.34,0.87,m));
        let tint=mix3(tint,shell,crate::scene::lagoon_mix(z));
        let ash=mix3(hex(0x241c26),hex(0x805449),smoothstep(0.18,0.82,m));
        let tint=mix3(tint,ash,crate::scene::ember_mix(z));
        let ooze=mix3(hex(0x1a253d),hex(0x769bb3),smoothstep(0.23,0.89,m));
        let tint=mix3(tint,ooze,crate::scene::abyss_mix(z));
        let bed = if z < -339. {abyss_height(x,z)} else if z < -265. {ember_height(x,z)} else if z < -205. {lagoon_height(x,z)} else if z < -130. {atoll_height(x,z)} else if z < -78. {kelp_height(x,z)} else if z < -42. {court_height(x,z)} else {
            let h = wreck::shoal(x,z,profile(reef,x,z,y));
            if blend>0. {lerp(h,court_height(x,z),blend)} else {h}
        };
        mb.v(
            Vec3::new(x, bed, z),
            Vec3::ZERO,
            tint,
            SAND,
            [0.; 4],
        );
    }
    // Offset the samples, vary the diagonals and accumulate area-weighted
    // normals to prevent regular facets at shallow angles.
    for j in 1..points.len() / cols {
        for i in 1..cols {
            let c = start + (j * cols + i) as u32;
            let a = c - cols as u32 - 1;
            let b = a + 1;
            let d = c - 1;
            let tris = if hash2(i as i32, j as i32 - EXTRA as i32, 944) < 0.5 {
                [[a, d, c], [a, c, b]]
            } else {
                [[a, d, b], [b, d, c]]
            };
            for [u, v, w] in tris {
                let pos = |idx: u32| Vec3::from(mb.verts[idx as usize].pos);
                let n = (pos(v) - pos(u)).cross(pos(w) - pos(u));
                for id in [u, v, w] {
                    let r = &mut mb.verts[id as usize].nrm;
                    *r = (Vec3::from(*r) + n).to_array();
                }
                mb.tri(u, v, w);
            }
        }
    }
    for vertex in &mut mb.verts[start as usize..] {
        vertex.nrm = Vec3::from(vertex.nrm).normalize().to_array();
    }
}

// A clast's outline is a section through several worn fracture planes.
// Large paving fragments in the sanctuary share a fissure and separate
// along it, exposing dark, encrusted side faces under a pale worn rim.
fn clast(bed: Bed, mb: &mut Mb, rng: &mut Rng, reef: Reef, x: f32, z: f32, r: f32, theta: f32) {
    use glam::vec3 as v;
    let (anchor, up) = bed.anchor(mb, x, z, r);
    // Isolate surface variation from the spacing of the next stone.
    let mut grain = Rng::new(rng.next_u64());
    // Preserve the original stone silhouettes. Only their mineral colours
    // change over the wider stretch of water between the two reefs.
    let shape = if z < -38. { Reef::Ruins } else { reef };
    let paver = shape == Reef::Ruins && r >= 0.275 && z > -12.;
    let stone = |kind| match kind {
        Reef::Lagoon => (0.38, 0.74, 0.49, 0x987356, 0xf5dec1, 0x5d855b),
        Reef::Ember => (0.78, 0.81, 0.68, 0x231f27, 0x855241, 0x95341d),
        Reef::Moonveil => (0.48, 0.47, 0.44, 0x283444, 0x7497bc, 0x564288),
        Reef::Abyss => (0.91, 0.76, 0.64, 0x141724, 0x366889, 0x457077),
        Reef::Pacific => (0.36, 0.61, 0.53, 0xb57768, 0xf7e4ce, 0xb5716f),
        Reef::Kelp => (0.51, 0.84, 0.39, 0x343338, 0x89846f, 0x789033),
        Reef::Ruins if paver => (0.28, 0.78, 0.79, 0x505651, 0xb6bdac, 0x1e5a4e),
        Reef::Ruins => (0.44, 0.66, 0.55, 0x394a44, 0x97937e, 0x36716a),
    };
    let (rise, depth, bevel, ..) = stone(shape);
    let (_, _, _, base, pale, crust) = stone(reef);
    let (_, _, _, court_base, court_pale, court_crust) = stone(Reef::Ruins);
    let t = court_mix(z);
    let base = mix3(hex(base), hex(court_base), t);
    let pale = mix3(hex(pale), hex(court_pale), t);
    let crust = mix3(hex(crust), hex(court_crust), t);
    let near = z > -11. && r > 0.13;
    let (sides, rows) = if paver {
        (28, 7)
    } else if near {
        (14, 5)
    } else {
        (9, 3)
    };
    let h = r * rise * grain.range(0.69, 1.07);
    let yaw = theta + grain.sym() * if paver { 0.12 } else { 0.63 };
    let frame = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(yaw);
    let phase = grain.range(0., TAU);
    let split = paver && grain.chance(0.76);
    let fract = grain.range(-0.12, 0.14);
    let mood = grain.f32().powf(1.35);
    let seed = (grain.next_u64() & 0x00ff_ffff) as u32;
    let exposure = grain.range(0.29, 0.78);
    let slab_color = mix3(base, pale, mood);
    for shard in 0..if split { 2 } else { 1 } {
        let sign = if shard == 0 { -1. } else { 1. };
        let pivot = if split { sign * 0.42 + fract } else { 0. };
        let rock_side = if paver {
            1.
        } else if shape == Reef::Kelp {
            0.73
        } else {
            0.87
        };
        let tilt = grain.sym() * if paver { 0.36 } else { 0.19 };
        let shear = grain.range(-0.17, 0.17);
        let age = grain.range(0.72, 1.12);
        let hole = if split { 0.016 * sign } else { 0. };
        let at = |u: f32, w: f32, y: f32| {
            anchor
                + frame
                    * v(
                        (u + hole) * r,
                        h * (y + tilt * w + shear * (u - pivot) - exposure),
                        w * r * depth,
                    )
        };
        let start = mb.verts.len() as u32;
        for i in 0..sides {
            let a = (i as f32 + 0.37) * TAU / sides as f32;
            let (dz, dx) = a.sin_cos();
            let mut reach = 1.1f32;
            for k in 0..if paver { 8 } else { 6 } {
                let q = k as f32 * TAU / if paver { 8. } else { 6. };
                let (nz, nx) = q.sin_cos();
                let cut = if paver && k % 2 == 1 { 1.12 } else { 0.88 };
                let distance = cut + 0.105 * (q * 3. + phase).sin() - nx * pivot;
                let cosine = nx * dx + nz * dz;
                if cosine > 0.01 {
                    reach = reach.min(distance / cosine);
                }
            }
            if split && dx * sign < 0. {
                reach = reach.min((fract - pivot) / dx);
            }
            let crack = split && (pivot + reach * dx - fract).abs() < 0.045;
            let rough =
                0.66 * (3. * a + phase).cos() + 0.29 * (8. * a - phase).sin() + 0.17 * grain.sym();
            let edge = if crack {
                0.985 + 0.047 * rough
            } else {
                0.951 + 0.105 * rough
            };
            for j in 0..rows {
                let (wide, y, tone) = match (rows, j) {
                    (_, 0) => (0.74, -1.52, 0.19),
                    (_, 1) => (1., 0.47, 0.53),
                    (3, 2) => (bevel, 0.87, 0.83),
                    (_, 2) => (0.945, 0.75, 0.62),
                    (_, 3) => (bevel, 0.91, 1.07),
                    (5, 4) => (0.31, 0.99, 0.97),
                    (_, 4) => (0.63, 0.94, 0.96),
                    (_, 5) => (0.39, 0.99, 0.98),
                    _ => (0.19, 1., 0.94),
                };
                let d = wide * reach * edge * rock_side;
                let u = pivot + d * dx;
                let w = d * dz;
                let weather = fbm2(u * 5., w * 5., 2, seed) - 0.5;
                let chips = if j < 4 { rough * 0.089 } else { 0. };
                let crest = if paver { 0.14 } else { 0.28 };
                let pos = at(u, w, y + chips + weather * crest);
                let tide = smoothstep(0.25, 0.82, weather + 0.63 * (1. - tone) + 0.26 * wide);
                let vein = 1. - smoothstep(0.016, 0.057, (u * 0.55 + w + weather * 0.27).abs());
                let m = mix3(slab_color, crust, 0.81 * tide);
                let col = mul3(
                    m,
                    age * tone
                        * (1. + weather * 0.52 - vein * 0.35)
                        * if crack && j < 3 { 0.38 } else { 1. },
                );
                mb.v(pos, up, col, 17., [0.; 4]);
            }
        }
        let top = mb.v(at(pivot, 0., 1.), up, mul3(slab_color, age), 17., [0.; 4]);
        for i in 0..sides {
            let a = start + i * rows;
            let b = start + (i + 1) % sides * rows;
            let c = start + (i + sides - 1) % sides * rows;
            for j in 0..rows {
                let pos = |n: u32| Vec3::from(mb.verts[n as usize].pos);
                let above = if j + 1 == rows { top } else { a + j + 1 };
                let slope = pos(above) - pos(a + j.saturating_sub(1));
                let tangent = pos(b + j) - pos(c + j);
                let normal = slope.cross(tangent).try_normalize().unwrap_or(up);
                mb.verts[(a + j) as usize].nrm = normal.to_array();
                if j + 1 == rows {
                    mb.tri(a + j, top, b + j);
                } else {
                    mb.quad(a + j, a + j + 1, b + j + 1, b + j);
                }
            }
        }
    }
}

fn scatter(bed: Bed, mb: &mut Mb, reef: Reef, seed: u64) {
    let mut rng = Rng::new(seed ^ (0x89a4 + reef as u64 * 179));
    let density = [62, 91, 68, 92, 55, 95, 76][reef as usize];
    // Leave a path through the middle. Strand lines collect in trailing
    // arcs along the two sides, with a few fragments crossing the path.
    for i in 0..density {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let cx = side * rng.range(1.1, 10.2);
        let cz = rng.range(-9.8, 2.6);
        let yaw = rng.range(-0.65, 0.65);
        let size = rng.range(0.07, 0.30);
        for j in 0..11 {
            let u = rng.sym();
            let x = cx + u * 1.42;
            let z = cz + u * yaw + 0.32 * u * u + rng.sym() * 0.28;
            let r = if j == 0 {
                size
            } else {
                size * rng.range(0.12, 0.66)
            };
            let angle = yaw + rng.sym() * 0.57;
            if !residents::in_lane(x, z, r) {
                clast(bed, mb, &mut rng, reef, x, z, r, angle);
            }
        }
    }
    // Receding gravel bars break up old rock intersections and provide scale.
    for _ in 0..62 {
        let cx = rng.range(-19., 19.);
        let cz = rng.range(-44., -16.);
        for j in 0..9 {
            let x = cx + rng.sym() * 2.85;
            let z = cz + rng.sym() * 1.32;
            let r = rng.range(0.19, 1.05) * if reef == Reef::Pacific { 0.31 } else { 1. }
                / (1. + 0.24 * j as f32);
            let yaw = rng.range(-0.74, 0.74);
            clast(bed, mb, &mut rng, reef, x, z, r, yaw);
        }
    }
    if reef == Reef::Ruins {
        // A discontinuous line of fallen paving stones, mostly under silt.
        for i in 0..19 {
            let x = -3.8 + 0.43 * i as f32 + rng.sym() * 0.33;
            let z = -1.2 - 0.31 * i as f32 + rng.sym() * 0.23;
            let r = rng.range(0.28, 0.71);
            let yaw = 1.24 + rng.sym() * 0.32;
            clast(bed, mb, &mut rng, reef, x, z, r, yaw);
        }
    }
}

pub(super) fn build(mb: &mut Mb, seed: u64) -> ([Range<u32>; 7], [residents::Trail; 7], [u32; 7]) {
    // A denser near field keeps the contact edge of small objects intact.
    let mut points = Vec::new();
    for j in -(EXTRA as i32)..(ROWS-EXTRA) as i32 {
        for i in 0..COLS {
            // Preserve contour resolution across the visible distant sand bank.
            let u = i as f32 - 182. + 0.082 * (hash2(i as i32, j, 73) * 2. - 1.);
            let v = j as f32 - 315. + 0.082 * (hash2(i as i32, j, 97) * 2. - 1.);
            let x = u * 0.103 + u.signum() * (u.abs() - 77.).max(0.).powi(2) * 0.0038;
            let z = v * 0.089 + v.signum() * (v.abs() - 58.).max(0.).powi(2) * 0.00057
                - (-v - 254.).max(0.).powi(2) * 0.012
                + (v - 199.).max(0.).powi(2) * 0.0055;
            // A single triangulation continues through the strait. Keep all
            // legacy samples from the opening through the far shore in place.
            let z = if v < -212. { -32.38612 + (v+212.)*0.136 - (-v-2489.).max(0.).powi(2)*0.0039 } else { z };
            points.push([x, if z < -42. {0.} else {floor_height(x,z)}, z]);
        }
    }
    // This build has one continuous cove. Alias the preview slots rather
    // than allocating six hidden terrains or loading unrelated cast files.
    let reef = Reef::Moonveil;
    let (range, trail, end) = {
        let start = mb.idx.len() as u32;
        let bed = Bed {
            vertex: mb.verts.len(),
            index: mb.idx.len(),
        };
        grid(mb, reef, &points, COLS);
        debug_assert_eq!(mb.idx.len() as u32 - start, SURFACE);
        scatter(bed, mb, reef, seed);
        let ridge = mb.verts.len();
        reef_stone(mb, reef);
        // Lower the original back ridge under the arch. Never lower the
        // new rocks and scatter that are seated on the sampled seabed.
        for v in &mut mb.verts[ridge..] {
            v.pos[1] -= 3.2 * smoothstep(16., 25., -v.pos[2]);
        }
        geology::margins(mb, bed, reef);
        geology::cove(mb, bed, seed);
        let prop_start = mb.verts.len();
        landmarks::build(bed, mb, reef);
        let prop = prop_start..mb.verts.len();
        for v in &mut mb.verts[bed.vertex..bed.vertex + COLS * ROWS] {
            // The second sway component is temporary storage during scatter.
            let shade = 1. - v.sway[1];
            for c in &mut v.col[..3] {
                *c *= shade;
            }
            v.sway[1] = 0.;
        }
        if matches!(
            reef,
            Reef::Lagoon | Reef::Pacific | Reef::Moonveil | Reef::Ruins
        ) {
            bed::shells(bed, mb, seed + reef as u64 * 73);
        }
        let end = mb.idx.len() as u32;
        let actor = mb.verts.len();
        residents::build(mb, reef);
        let trail = residents::contact::plan(bed, mb, reef, prop, actor..mb.verts.len());
        meadows(mb, reef, seed);
        tide_pool(mb, bed, reef, seed);
        (start..mb.idx.len() as u32, trail, end)
    };
    (
        std::array::from_fn(|_| range.clone()),
        std::array::from_fn(|_| trail.clone()),
        [end; 7],
    )
}

#[test]
fn cove_has_one_closed_finite_draw_range() {
    let mut mb = Mb {
        verts: Vec::new(),
        idx: Vec::new(),
    };
    let (beds, trails, ends) = build(&mut mb, 7);
    let k = Reef::Moonveil as usize;
    assert!(beds.iter().all(|r| r == &beds[k]));
    let range = &beds[k];
    {
        assert!(trails[k].clearance >= 0.099);
        assert!(trails[k]
            .nodes
            .windows(2)
            .all(|p| p[1][0] > p[0][0] && (p[1][1] - p[0][1]).abs() < 0.18));
        let kind = |i: u32| mb.verts[mb.idx[i as usize] as usize].col[3];
        assert!((range.start..ends[k]).any(|i| (20.0..28.0).contains(&kind(i))));
        assert!(range.end > ends[k] && kind(ends[k]) >= 30.);
        assert!((ends[k]..range.end).any(|i| kind(i) == PLANT));
        assert_eq!(range.start, 0);
        // Cap the extra detail separately from the growing strip of connected sand.
        assert!(range.len() - (SURFACE as usize) < 5_100_000 && range.len() % 3 == 0);
        let ids = &mb.idx[range.start as usize..range.end as usize];
        let first = *ids.iter().min().unwrap() as usize;
        let end = *ids.iter().max().unwrap() as usize + 1;
        assert_eq!(first, 0);
        assert_eq!(end, mb.verts.len());
        assert!(ids[..SURFACE as usize]
            .iter()
            .all(|&i| mb.verts[i as usize].col[3] == SAND));
        let vertices = &mb.verts[first..end];
        assert!(vertices
            .iter()
            .all(|v| Vec3::from(v.pos).is_finite() && Vec3::from(v.nrm).is_normalized()));
        assert!(vertices[COLS * (ROWS - 1) + COLS / 2].pos[2] > 80.);
        assert!(vertices[COLS / 2].pos[2] < -469.);
    }
    assert_eq!(range.end as usize, mb.idx.len());
}
