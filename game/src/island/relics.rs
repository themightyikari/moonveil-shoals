//! Set a rigid, fully detailed Cove landmark into its surveyed Ocean berth.
use super::*;
use crate::scene::env::recovery;
use glam::Quat;
mod castaway;
mod fleet;
pub(super) use castaway::castaway;

fn grade(center: Vec3, r: f32) -> Vec2 {
    let mut slope = Vec2::ZERO;
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let step = vec2(a.sin(), a.cos()) * r;
        slope += step * (terrain::rock_top(center.x + step.x, center.z + step.y) - center.y);
    }
    (slope / (4. * r * r)).clamp_length_max(0.16)
}

// Two angles, each stored as twelve bits in the existing auxiliary float.
// This lets a clock turn about its own tilted spindle in any world.
fn bearing(axis: Vec3) -> f32 {
    let az = (axis.x.atan2(axis.z) / std::f32::consts::TAU * 4096.)
        .round()
        .rem_euclid(4096.);
    let el = ((axis.y.asin() / std::f32::consts::PI + 0.5) * 4095.).round();
    el * 4096. + az
}

// Include the sweep of all three hands in collision even between ticks.
fn dial(m: &mut Mesh, hub: Vec3, axis: Vec3, size: f32) {
    let x = axis.cross(Vec3::Y).normalize();
    let y = axis.cross(x);
    for i in -6..=6 {
        for j in -6..=6 {
            if i * i + j * j <= 37 {
                m.block(
                    hub + (axis * 0.278 + (x * i as f32 + y * j as f32) * 0.23) * size,
                    0.24 * size,
                );
            }
        }
    }
}

// Wreckage traps sediment. Where the bottom recedes underneath a rigid hull,
// form a local bank from the actual keel, feet and low debris. The outermost
// samples terminate below the existing floor and never leave a vertical seam.
struct Bank {
    width: usize,
    lower: Vec2,
    y: Vec<f32>,
}
impl Bank {
    // Match the original tile's two triangles and all four shaded attributes
    // at the join. The grid is emitted row-major by terrain::ocean::tile.
    fn surface(tile: &Mesh, q: Vec2) -> (Vec3, Vec3, f32, f32, f32) {
        let p = q.clamp(Vec2::ZERO, Vec2::splat(63.99999));
        let i = p.x as usize + 65 * p.y as usize;
        let d = p.fract();
        let cell = p.x as usize + 64 * p.y as usize;
        let (indices, weights) = if tile.idx[cell * 6 + 2] == (i + 1) as u32 {
            // Ocean flips the diagonal on folded quads. Sample the actual
            // floor triangle so no dark straight line crosses the deposit.
            if d.x + d.y <= 1. {
                ([i, i + 1, i + 65], [1. - d.x - d.y, d.x, d.y])
            } else {
                (
                    [i + 65, i + 1, i + 66],
                    [1. - d.x, 1. - d.y, d.x + d.y - 1.],
                )
            }
        } else if d.x > d.y {
            ([i, i + 1, i + 66], [1. - d.x, d.x - d.y, d.y])
        } else {
            ([i, i + 65, i + 66], [1. - d.y, d.y - d.x, d.x])
        };
        let (mut color, mut normal, mut mat, mut ao, mut y) = (Vec3::ZERO, Vec3::ZERO, 0., 0., 0.);
        for (j, w) in indices.into_iter().zip(weights) {
            let v = &tile.vtx[j];
            color += Vec3::from(v.col) * w;
            normal += Vec3::from(v.n) * w;
            mat += v.mat * w;
            ao += v.aux * w;
            y += v.p[1] * w;
        }
        (color, normal, mat, ao, y)
    }
    fn height(&self, p: Vec3) -> f32 {
        let u = (vec2(p.x, p.z) - self.lower) * 4.;
        let i = self.width * (u.y as usize) + u.x as usize;
        let d = u.fract();
        let a = self.y[i];
        let c = self.y[i + self.width + 1];
        let y = if d.x > d.y {
            let b = self.y[i + 1];
            a + (b - a) * d.x + (c - b) * d.y
        } else {
            let b = self.y[i + self.width];
            a + (b - a) * d.y + (c - b) * d.x
        };
        y.max(terrain::rock_top(p.x, p.z))
    }
    // Project the underside of the actual wreck onto the sediment grid.
    // Sparse vertex bins then expand into a soft penumbra. A buried float
    // shades its footprint much more than a wing three metres off the bed.
    fn occlusion(
        vertices: &[Vertex],
        lower: Vec2,
        width: usize,
        center: Vec3,
        slope: Vec2,
    ) -> Vec<f32> {
        let mut bins = vec![0f32; width * width];
        for v in vertices {
            let d = Vec3::from(v.p) - center;
            let h = (d.y - slope.dot(vec2(d.x, d.z))).max(0.);
            let p = (vec2(v.p[0], v.p[2]) - lower) * 4.;
            if p.min_element() < 4. || p.max_element() >= width as f32 - 4. {
                continue;
            }
            let i = p.y.round() as usize * width + p.x.round() as usize;
            bins[i] = bins[i].max(1. / (1. + h * 0.23));
        }
        let mut cover = vec![0f32; bins.len()];
        for (i, h) in bins.into_iter().enumerate() {
            if h <= 0. {
                continue;
            }
            let reach = 6.8 - 3.6 * h;
            let x = i % width;
            let z = i / width;
            for row in z.saturating_sub(6)..=(z + 6).min(width - 2) {
                for col in x.saturating_sub(6)..=(x + 6).min(width - 2) {
                    let dx = col as f32 - x as f32;
                    let dz = row as f32 - z as f32;
                    let k = (1. - (dx * dx + dz * dz) / (reach * reach)).max(0.);
                    let index = row * width + col;
                    cover[index] = cover[index].max(h * k * k);
                }
            }
        }
        let mut temp = vec![0.; cover.len()];
        for d in [1, width] {
            for i in d * 2..cover.len() - d * 2 {
                temp[i] = 0.375 * cover[i]
                    + 0.25 * (cover[i - d] + cover[i + d])
                    + 0.0625 * (cover[i - d * 2] + cover[i + d * 2]);
            }
            std::mem::swap(&mut temp, &mut cover);
        }
        cover
    }
    fn build(
        m: &mut Mesh,
        center: Vec3,
        slope: Vec2,
        r: f32,
        feet: &[Vec3],
        aircraft: Option<usize>,
    ) -> Self {
        let origin = vec2(center.x, center.z);
        let lower = (origin - r - 2.).floor();
        let width = ((2. * r + 6.).ceil() as usize) * 4 + 1;
        let len = width * width;
        let shadow = aircraft.map_or_else(
            || vec![0.; len],
            |first| Self::occlusion(&m.vtx[first..], lower, width, center, slope),
        );
        let mut dist = vec![100i32; len];
        let bed = pacific::sample(world::active().seed, center);
        let flow = vec2(bed.out.x, bed.out.z);
        let mut bars = vec![0f32; len];
        for p in feet {
            let u = ((vec2(p.x, p.z) - lower) * 4.).round();
            if u.min_element() < 7. || u.max_element() >= width as f32 - 7. {
                continue;
            }
            let i = u.y as usize * width + u.x as usize;
            if dist[i] == 0 {
                continue;
            }
            for z in -7..=7 {
                for x in -7..=7 {
                    let j = (i as i32 + x + z * width as i32) as usize;
                    dist[j] = dist[j].min(x * x + z * z);
                    // A crescent of deposited sand stretches farther down
                    // the current after passing a float or a buried spar.
                    if bed.sand > 0.2 {
                        let d = vec2(x as f32, z as f32);
                        let along = (d.dot(flow) - 1.34) * 0.193;
                        let across = d.perp_dot(flow) * 0.265;
                        bars[j] =
                            bars[j].max((1. - along * along - across * across).max(0.).powi(2));
                    }
                }
            }
        }
        let coord = |i: usize| lower + vec2((i % width) as f32, (i / width) as f32) * 0.25;
        let mut y = Vec::with_capacity(len);
        let mut above = vec![false; len];
        for i in 0..len {
            let q = coord(i);
            let floor = terrain::rock_top(q.x, q.y);
            let ridge = (q.x * 2.47 + q.y * 3.25).sin() * (1.29 * q.y - q.x * 1.72).cos();
            let d = (dist[i] as f32).sqrt();
            let drop = (d - 1.2).max(0.);
            let cap = center.y + slope.dot(q - origin) + ridge * 0.022
                - drop * drop * (0.064 + ridge * 0.019);
            let top = if d >= 7. {
                floor - 0.12
            } else if bed.sand > 0.2 {
                let cross = q.perp_dot(flow);
                let run = q.dot(flow);
                let wave =
                    0.5 + 0.5 * (cross * 3.64 + 0.71 * (run * 1.52).sin() + 0.66 * ridge).sin();
                // Flow piles up at the edge of a sunken panel. Keep its
                // centre partly exposed instead of burying the whole wing.
                let rim = 0.45 + 0.55 * (d * 0.47).min(1.);
                let drift = bed.sand * bars[i] * rim * (0.081 + 0.112 * wave + 0.016 * ridge);
                cap.max(floor - 0.093 * (1. - bars[i])) + drift
            } else {
                cap.max(floor - 0.12)
            };
            let top = if shadow[i] > 0.015 {
                top.max(floor + 0.012 + shadow[i] * 0.022)
            } else {
                top
            };
            y.push(top);
            above[i] = top > floor + 0.003;
        }
        let mut ids = vec![u32::MAX; len];
        let key = (origin / 64.).floor();
        let tile = terrain::tile(key.x as i32, key.y as i32, true);
        // A seed switch can retire this job while resolving its terrain.
        if tile.vtx.len() != 65 * 65 {
            return Self { lower, width, y };
        }
        let corner = key * 64.;
        // Hull ownership is independent of sediment shading. Long wings
        // may span two tiles or cross a corner. Resolve those lazily.
        let mut neighbours = std::collections::HashMap::new();
        for i in width + 1..len - 2 * width - 1 {
            if i % width == 0 || i % width >= width - 2 {
                continue;
            }
            let corners = [i, i + width, i + width + 1, i + 1];
            if !corners.iter().any(|&j| above[j]) {
                continue;
            }
            let [a, b, c, d] = corners.map(|j| {
                if ids[j] == u32::MAX {
                    let q = coord(j);
                    let n =
                        vec3(y[j - 1] - y[j + 1], 0.50, y[j - width] - y[j + width]).normalize();
                    let cell = (q / 64.).floor();
                    let (color, normal, mat, ao, bed) = if cell == key {
                        Self::surface(&tile, q - corner)
                    } else {
                        let other = neighbours
                            .entry(cell.as_ivec2())
                            .or_insert_with(|| terrain::tile(cell.x as i32, cell.y as i32, true));
                        if other.vtx.len() == 65 * 65 {
                            Self::surface(other, q - cell * 64.)
                        } else {
                            Self::surface(&tile, q - corner)
                        }
                    };
                    let lift = ((y[j] - bed) / 0.38).clamp(0., 1.);
                    let normal = normal
                        .lerp(n, lift * lift * (3. - 2. * lift))
                        .normalize_or(Vec3::Y);
                    // Solid for clearance::build. The vertex shader decodes
                    // motion.x back to the interpolated seafloor material.
                    let shade = (1. - 0.22 * bars[j] * lift) * (1. - 0.64 * shadow[j]);
                    ids[j] = m.v(vec3(q.x, y[j], q.y), normal, color, 4.625, ao * shade);
                    m.motion([mat, 0., 0., 0.]);
                }
                ids[j]
            });
            m.quad(a, b, c, d);
        }
        Self { lower, width, y }
    }
}

// A broken ledge tends to carry a few shoulder stones, a trail of smaller
// pieces and a bank of grains in the lee. Pick actual feet of the geometry
// as the source of each pile, avoiding a ring around the site marker.
fn scree(
    m: &mut Mesh,
    id: usize,
    small: bool,
    center: Vec3,
    radius: f32,
    feet: &[Vec3],
    bank: Option<&Bank>,
) {
    if feet.is_empty() {
        return;
    }
    let seed = (u64::from(center.x.to_bits()) << 32) | u64::from(center.z.to_bits());
    let mut rng = crate::util::Rng::new(seed ^ 0xfa81_671b);
    let tint = Vec3::from(
        [
            [0.37, 0.39, 0.58],
            [0.70, 0.61, 0.49],
            [0.41, 0.49, 0.39],
            [0.41, 0.32, 0.34],
            [0.45, 0.51, 0.55],
            [0.25, 0.30, 0.44],
            [0.61, 0.56, 0.45],
        ][id],
    );
    let mut taken = Vec::new();
    let limit = if small { 4 } else { 10 };
    for _ in 0..limit * 5 {
        let mut p = feet[rng.next_u64() as usize % feet.len()];
        let outward = (p - center).with_y(0.).normalize_or(Vec3::X);
        let along = outward.cross(Vec3::Y);
        let s = if small {
            rng.range(0.15, 0.44)
        } else {
            rng.range(0.22, 0.69)
        };
        p += outward * s * rng.range(0.14, 1.27);
        if (p - center).with_y(0.).length() + s > radius
            || taken
                .iter()
                .any(|prev: &Vec3| (*prev - p).length() < s * 1.77)
        {
            continue;
        }
        taken.push(p);
        let count = 4 + (rng.next_u64() % 10) as usize;
        for k in 0..count {
            let plume = if k == 0 { 0. } else { rng.range(0.33, 1.41) };
            let q = p + s * (outward * rng.range(-0.36, 1.12) + along * rng.sym() * 1.68) * plume;
            if (q - center).with_y(0.).length() > radius {
                continue;
            }
            let width = if k == 0 {
                s
            } else {
                s * rng.range(0.10, 0.49) / (0.51 + plume)
            };
            let h = width * rng.range(0.34, 0.91);
            let axes = vec3(
                width * rng.range(0.72, 1.41),
                h,
                width * rng.range(0.59, 1.),
            );
            let level = if id == 6 && k == 0 {
                if taken.len() == 1 {
                    17
                } else {
                    16
                }
            } else if width > 0.24 {
                12 + (rng.next_u64() % 4) as usize
            } else {
                (rng.next_u64() % 12) as usize
            };
            let floor = bank.map_or_else(|| terrain::rock_top(q.x, q.z), |b| b.height(q));
            let pos = q.with_y(floor - h * rng.range(0.05, 0.34));
            let mut turn = Quat::from_rotation_y(rng.range(0., std::f32::consts::TAU));
            if level == 17 {
                turn *= Quat::from_rotation_z(1.39);
            }
            let piece = recovery::stone(level);
            let start = m.vtx.len() as u32;
            let tone = tint * rng.range(0.71, 1.18);
            for v in &piece.vertices {
                let n = (turn * (Vec3::from(v.nrm) / axes)).normalize_or(Vec3::Y);
                let p = pos + turn * (Vec3::from(v.pos) * axes);
                let ao = (0.78 + 0.21 * n.y).clamp(0.46, 0.98);
                let c = if level >= 16 {
                    Vec3::from_slice(&v.col).powf(1. / 2.18)
                } else {
                    tone * (0.88 + 0.12 * n.y)
                };
                m.v(p, n, c, 1.25, ao);
            }
            m.idx.extend(piece.indices.iter().map(|i| start + *i));
        }
        if taken.len() >= limit {
            break;
        }
    }
}

pub fn place(m: &mut Mesh, id: usize, small: bool, center: Vec3, yaw: f32, scale: f32) {
    // Ray tracing and rasterization can build the same chart site separately.
    // The finish must be independent of submission order and camera position.
    let variant = world::key(
        world::active().seed,
        0x666c_6565_7400,
        center.x.floor() as i32,
        center.z.floor() as i32,
        id as u64,
    ) % 5;
    place_variant(m, id, small, center, yaw, scale, variant as usize);
}

pub fn place_variant(
    m: &mut Mesh,
    id: usize,
    small: bool,
    center: Vec3,
    yaw: f32,
    scale: f32,
    ordinal: usize,
) {
    let shape = recovery::model(id, small);
    let vessel = (!small && id != 5 && world::active().generator >= 5)
        .then(|| fleet::Vessel::new(id, ordinal % 5));
    let radius = if small {
        2.5
    } else {
        [7., 7., 8., 8., 10., 9., 9.][id]
    } * scale;
    let height = if small {
        [2.6, 3.1, 4., 4.6, 4.2, 5.4, 5.25][id]
    } else {
        [6.8, 6.8, 5.6, 5.5, 5.6, 3.3, 5.4][id]
    } * scale;
    let slope = grade(center, radius * 0.58);
    let up = vec3(-slope.x, 1., -slope.y).normalize();
    let orientation = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(yaw);
    let size = (radius / (shape.radius + shape.height * slope.length()))
        .min(height / shape.height)
        .min((-center.y - 0.55).max(0.5) / (shape.height + shape.radius * slope.length()));
    // Fittings sit at different authored heights. A sunken hull should bite
    // into the bottom, while broad, loose piles of bones and shells would
    // disappear if pushed down by the same amount.
    let sink = if small {
        0.023
    } else {
        [0.10, 0.03, 0.06, 0.06, 0.038, 0.012, 0.074][id]
    };
    let anchor = center - Vec3::Y * (sink * size);
    let hub = anchor + orientation * (recovery::spindle() * size);
    let axis = orientation * recovery::AXIS;
    let packed = bearing(axis);
    if id == 5 && small {
        dial(m, hub, axis, size);
    }
    let first = m.vtx.len() as u32;
    m.vtx.reserve(shape.vertices.len());
    m.idx.reserve(shape.indices.len());
    // 4.25 is solid on the CPU. Clearance is built from the exact triangles
    // emitted here, including apertures in rails and space between the ribs.
    let mut feet = Vec::new();
    for (index, v) in shape.vertices.iter().enumerate() {
        let (mut local, mut normal, mut col) = (
            Vec3::from(v.pos),
            Vec3::from(v.nrm),
            Vec3::from_slice(&v.col),
        );
        let mut payload=v.sway;
        if let Some(ship) = &vessel {
            if matches!(v.sway[0] as i32,21|25) && v.sway[1]==0. {
                payload=ship.fibre(local,normal,v.sway[0]);
            }
            col = ship.paint(local, v.sway[0] as i32, col);
            local = ship.fit(local);
            normal = ship.normal(normal);
        }
        let mut p = anchor + orientation * (local * size);
        // Let feet, sunken planks and debris settle against the actual
        // triangulated bottom. Fade smoothly into the rigid superstructure.
        // Upward movement must taper over at least 1.5 times its height
        // to avoid folding. A downward drop only stretches the interval,
        // so extend to the actual seabed even at the lip of a hollow.
        let rise = local.y * size;
        if small && rise < 1.48 {
            let grade = center.y + slope.dot(vec2(p.x - center.x, p.z - center.z));
            let residual = (terrain::rock_top(p.x, p.z) - grade).min(0.69);
            let width = 0.31 + 1.55 * residual.abs().min(0.69);
            let blend = ((rise - 0.10) / width).clamp(0., 1.);
            p.y += residual * (1. - blend * blend * (3. - 2. * blend));
        }
        if index % (if small { 17 } else { 4 }) == 0 && (-0.35..0.23).contains(&rise) {
            feet.push(p);
        }
        let n = (orientation * normal).normalize_or(Vec3::Y);
        let ao = (0.74 + (p.y - center.y) * 0.28).clamp(0.63, 0.97);
        if v.sway[2] != 0. {
            m.v(p, n, col, 4.375, packed);
            // Both gold hands and luminous markers run clockwise. The sign
            // stores the marker's material while the magnitude stores speed.
            let speed = if v.sway[3] > 0. {
                -v.sway[2]
            } else {
                v.sway[2]
            };
            m.motion((p - hub).extend(speed).to_array());
        } else {
            m.v(p, n, col, 4.25, ao);
            m.motion(payload);
        }
    }
    m.idx.extend(shape.indices.iter().map(|i| first + *i));
    if let Some(ship) = &vessel {
        ship.fittings(m, anchor, orientation, size);
    }
    let bank = (!small).then(|| {
        Bank::build(
            m,
            center,
            slope,
            radius,
            &feet,
            (id == 4).then_some(first as usize),
        )
    });
    scree(m, id, small, center, radius, &feet, bank.as_ref());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spindle_round_trips_for_every_compass_heading() {
        for i in 0..64 {
            let turn = Quat::from_rotation_y(i as f32 * std::f32::consts::TAU / 64.);
            let axis = turn * recovery::AXIS;
            let code = bearing(axis) / 4096.;
            let az = code.fract() * std::f32::consts::TAU;
            let el = (code.floor() / 4095. - 0.5) * std::f32::consts::PI;
            let decoded = vec3(az.sin() * el.cos(), el.sin(), az.cos() * el.cos());
            assert!(axis.distance(decoded) < 0.001);
        }
    }
}
