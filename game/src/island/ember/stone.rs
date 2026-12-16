use super::*;
const BASALT: f32 = 21.;
const SPARK: f32 = 23.;
const UP: Vec3 = Vec3::Y;
fn radial(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
fn owned(p: Vec3, i: i32, j: i32) -> bool {
    (p.x / 64.).floor() as i32 == i && (p.z / 64.).floor() as i32 == j
}

impl Field {
    // Main channel and the young subsidiary fractures which branch away from it.
    // Warp in the same world frame as the terrain shelf. Newly exposed tongues
    // of melt have narrow white tips and wider semi-solid black banks.
    fn split(&self, p: Vec3) -> [f32; 3] {
        let q = p - self.fissure;
        let z = q.dot(self.along);
        let stone = self.noise(p, 1.6, 0x135);
        let fleck = self.noise(p, 0.52, 0x181);
        let x = q.dot(self.side()) - self.offset(z) + 0.31 * stone + 0.11 * fleck;
        let wave = (1.36 * z + self.phase + 1.2 * stone).sin();
        let lobe = (0.51 * z - 1.9 * self.phase + 0.51 * wave).cos();
        let span = self.width
            * (0.83 + 0.17 * wave + 0.32 * lobe + 0.14 * stone + 0.12 * fleck)
            * ramp(25.2, 18., z.abs());
        let mut hot = span - x.abs();
        let mut temperature = 1. - 0.22 * fleck.abs() - 0.15 * stone.abs();
        for j in 0..7 {
            let a = j as f32 * 6.06 - 19. + 0.88 * (self.phase + j as f32).cos();
            let s = if (j % 2 == 0) ^ (self.turn > 0.) {
                1.
            } else {
                -1.
            };
            let reach = (z - a) * (if j % 3 == 0 { -1. } else { 1. });
            if !(-0.4..6.2).contains(&reach) {
                continue;
            }
            let side =
                (reach * (0.362 + 0.077 * self.turn) + 0.34 * (reach * 1.44).sin() + 0.31 * stone)
                    * s;
            let w = (0.36 + 0.11 * wave + 0.10 * stone) * ramp(6.2, 1.7, reach);
            let edge = w - (x - side).abs() - ramp(4.78, 6.2, reach) * 0.72;
            if edge > hot {
                hot = edge;
                temperature = 0.85 + 0.12 * fleck;
            }
        }
        // Fracture mouths open along the valley floor. Terminate branches
        // when they encounter the raised levee instead of climbing the wall.
        let altitude = p.y - (self.depth + self.slope * z);
        let end =
            ramp(25.6, 22., z.abs()) * ramp(2.94, 1.82, x.abs()) * ramp(0.19, -0.33, altitude);
        let melt = (ramp(-0.18, 0.34, hot) * temperature * end).clamp(0., 1.);
        let heat = ramp(-0.52, 0.14, hot) * end;
        [melt, heat, -(z + 32.)]
    }
    // Recursively split only the mesh triangles touching the narrow thermal
    // seam. Every new vertex lies on the plane of the original triangle so
    // even a bend over the diagonal of a steep tile has no floating sections.
    fn sheet(&self, m: &mut Mesh, points: [Vec3; 3], n: Vec3, depth: u8) {
        if depth > 0 {
            let [a, b, c] = points;
            let l = (a + b) * 0.5;
            let u = (b + c) * 0.5;
            let w = (a + c) * 0.5;
            for face in [[a, l, w], [l, b, u], [w, u, c], [l, u, w]] {
                self.sheet(m, face, n, depth - 1)
            }
            return;
        }
        let heat = points.map(|p| self.split(p));
        if heat.iter().all(|h| h[1] < 0.003) {
            return;
        }
        let id = m.vtx.len() as u32;
        for (p, [melt, temp, d]) in points.into_iter().zip(heat) {
            // Bury the cold perimeter in the original triangles. Intersections
            // trace a broken crust rather than the square edge of a tessellation.
            let lift = -0.038 + temp * 0.047 + melt * 0.055;
            let base = vec3(0.107, 0.079, 0.086).lerp(vec3(0.68, 0.115, 0.052), melt);
            m.v(p + UP * lift, n, base, BASALT, 0.91);
            m.motion([melt, temp, d, 0.]);
        }
        m.tri(id, id + 1, id + 2);
    }
    fn tephra(&self, m: &mut Mesh, i: i32, j: i32) {
        let mut rng = Rng::new(self.key ^ 0x7a01);
        for jolt in 0..25 {
            let t = jolt as f32 * 1.78 - 21.4 + 0.59 * rng.sym();
            let q = self.channel(t) + self.side() * 0.42 * rng.sym();
            let mut g = Rng::new(world::mix(self.key ^ 0x736c6167 ^ jolt));
            if !owned(q, i, j) {
                continue;
            }
            let p = q.with_y(terrain::rock_top(q.x, q.z) + 0.09);
            let strong = g.chance(0.26);
            let count = if strong { 26 } else { 6 };
            let reach = if strong {
                g.range(2.3, 4.54)
            } else {
                g.range(0.44, 1.62)
            };
            for k in 0..count {
                let start = m.vtx.len() as u32;
                let offset = radial(TAU * g.f32()) * g.range(0.036, 0.29) + self.along * 0.13;
                let life = (k as f32 + g.f32()) / count as f32;
                let size = g.range(0.006, 0.028);
                let rise = reach * g.range(0.51, 1.);
                let tint = vec3(1., g.range(0.27, 0.71), g.range(0.016, 0.09));
                for n in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, UP, -UP] {
                    m.v(p, n, tint, SPARK, size);
                    m.motion([offset.x, offset.z, rise, life]);
                }
                for a in 0..4 {
                    let b = start + (a + 1) % 4;
                    m.tri(start + 4, b, start + a);
                    m.tri(start + 5, start + a, b);
                }
            }
        }
    }
}

// Polygonal cooling joints. Individual faces are broad and planar, with
// rounded bevels at the seams and mineral crust in each broken layer.
fn spine(m: &mut Mesh, base: Vec3, r: f32, h: f32, yaw: f32, lean: Vec3, live: bool, g: &mut Rng) {
    let ground = terrain::rock_top(base.x, base.z);
    let p = base.with_y(ground);
    let edge = g.range(0.016, 0.082);
    let glass = vec3(0.117, 0.115, 0.171).lerp(vec3(0.195, 0.246, 0.32), g.f32());
    let crystal = glass.lerp(vec3(0.48, 0.57, 0.66), g.range(0.39, 0.83));
    let heat = if live { g.range(0.12, 0.67) } else { 0. };
    let tilt = radial(g.f32() * TAU) * g.range(0.08, 0.34);
    let crown = (h * 0.35).min(0.27);
    let seams = (h / 2.19).floor().clamp(0., 5.) as usize;
    let mut profile = vec![(-1.06, 1.04, 0.36), (0.02, 1.02, 0.57)];
    for k in 1..=seams {
        let gap = h * (k as f32 + g.sym() * 0.27) / (seams + 1) as f32;
        profile.extend([
            (gap - 0.025, 1., 0.82),
            (gap, 0.94, 0.34),
            (gap + 0.042, 1., 0.72),
        ]);
    }
    profile.extend([(h - crown, 1., 0.88), (h - edge, 0.965, 0.9), (h, 0.88, 1.)]);
    let mut last = 0;
    for (row, &(y, s, ao)) in profile.iter().enumerate() {
        let start = m.vtx.len() as u32;
        let top = row == profile.len() - 1;
        let cap = ramp(h - crown, h, y);
        for k in 0..6 {
            let a = yaw + TAU * k as f32 / 6.;
            let face = radial(a + TAU / 12.);
            for u in [0.033, 0.967] {
                let rim = radial(a).lerp(radial(a + TAU / 6.), u);
                let q = p + lean * (y / h).clamp(0., 1.) + rim * (r * s);
                let height = if row == 0 {
                    terrain::rock_top(q.x, q.z).min(ground) - 0.22
                } else {
                    q.y + y + tilt.dot(rim) * cap * r
                };
                let v = q.with_y(height);
                let n = (face + UP * cap * 0.86 + rim * 0.05).normalize();
                let seam = if !live && row > 1 && ao < 0.46 {
                    0.84
                } else {
                    0.
                };
                let salt = (0.5 + 0.5 * (2.6 * v.y + 3.2 * v.x + 1.4 * v.z).sin()).powi(4);
                let tint = glass
                    .lerp(crystal, cap * 0.63)
                    .lerp(vec3(0.91, 0.58, 0.18), seam * (0.46 + 0.54 * salt))
                    .lerp(
                        vec3(0.38, 0.67, 0.66),
                        salt * if live { 0.03 } else { 0.23 },
                    )
                    * g.range(0.93, 1.04);
                m.v(v, n, tint, BASALT, ao);
                m.motion([0., heat * ramp(h * 1.34, 0., y), r, 0.]);
            }
        }
        if row > 0 {
            for k in 0..12 {
                let a = (k + 1) % 12;
                m.quad(last + k, start + k, start + a, last + a);
            }
        }
        if top {
            let center = m.v(p + lean + UP * (h + 0.025), UP, crystal, BASALT, 1.);
            m.motion([0., 0., r, 0.]);
            for k in 0..12 {
                m.tri(center, start + (k + 1) % 12, start + k);
            }
        }
        last = start;
    }
    let spans = (h / (1.1 * r)).ceil().max(1.) as u32;
    for k in 0..=spans {
        let u = k as f32 / spans as f32;
        m.block(p + UP * h * u + lean * u, r * 1.19);
    }
}

// Dense young colonies settle on newly cooled knuckles of basalt. The
// calcified tube is nearly rigid, but each red plume curls with the water.
// Motion and clearance use the same short-recruit rig as the reef nursery.
fn colony(m: &mut Mesh, p: Vec3, h: f32, g: &mut Rng) {
    let angle = g.f32() * TAU;
    let drift = radial(angle + 1.71);
    let count = 4 + g.below(6);
    let coral = vec3(1.76, 0.096, 0.046).lerp(vec3(1.55, 0.031, 0.233), g.f32());
    let chalk = vec3(0.98, 0.81, 0.53).lerp(vec3(0.72, 0.96, 0.91), g.f32());
    for j in 0..count {
        let a = angle + j as f32 * 2.39996;
        let d = radial(a);
        let size = h * (if j == 0 { 1. } else { g.range(0.46, 0.94) });
        let spread = if j == 0 {
            0.02
        } else {
            ((j + 1) as f32 / count as f32).sqrt() * g.range(0.29, 0.45)
        };
        let foot = p + d * h * spread * 0.27;
        let spine = |t: f32| {
            foot + d * (h * spread * t * (1.46 - 0.46 * t))
                + UP * (t * size - 0.155 * h)
                + drift * (0.061 * h * t * t)
        };
        let width = size * 0.068;
        let mut last = 0;
        for k in 0..=11 {
            let t = k as f32 / 11.;
            let q = spine(t);
            let step = (spine(t + 0.01) - spine(t - 0.01)).normalize();
            let neck = 0.71 + 0.088 * (31. * t + a).sin() + 0.26 * ramp(0.84, 1., t);
            let sides = 7u32;
            let row = m.vtx.len() as u32;
            for u in 0..sides {
                let n = radial(TAU * u as f32 / sides as f32 + a);
                let rim = (n - step * n.dot(step)).normalize();
                let color = vec3(0.51, 0.25, 0.11).lerp(chalk, 0.27 + 0.72 * t)
                    * (0.86 + 0.15 * (n.dot(d) + t));
                m.v(q + rim * width * neck, rim, color, 7., 0.065 * t * t);
                m.motion([foot.x, foot.z, 1., 0.21]);
                if k > 0 {
                    let v = (u + 1) % sides;
                    m.quad(last + u, row + u, row + v, last + v);
                }
            }
            last = row;
        }
        let throat = spine(1.);
        let iris = m.v(throat, UP, coral * 0.28, 7., 0.065);
        m.motion([foot.x, foot.z, 1., 0.21]);
        for k in 0..7u32 {
            m.tri(iris, last + (k + 1) % 7, last + k);
            let u = a + TAU * k as f32 / 7.;
            let lobe = radial(u);
            let r = g.range(0.139, 0.246) * size;
            let mut previous = 0;
            for step in 0..=5 {
                let t = step as f32 / 5.;
                let root = throat
                    + lobe * width * (0.34 + 0.59 * t + 0.98 * t * t)
                    + UP * r * (t - 0.085)
                    + drift * width * t * t * 0.83;
                let wing = UP.cross(lobe) * (0.019 + 0.44 * (3.12 * t).sin()) * width;
                let row = m.vtx.len() as u32;
                for edge in [-1.0_f32, 0., 1.] {
                    let q = root + wing * edge + lobe * width * (0.21 * (1. - edge * edge));
                    let n = (lobe + UP * 0.27 + UP.cross(lobe) * edge * 0.57).normalize();
                    let tint = coral.lerp(vec3(1.64, 0.69, 0.096), 0.46 * t.powi(3))
                        * (0.87 + 0.21 * (1. - edge.abs()));
                    m.v(q, n, tint, 7., 0.065 + 0.43 * t * t);
                    m.motion([foot.x, foot.z, 1., 0.21]);
                }
                if step > 0 {
                    for e in 0..2u32 {
                        m.quad(previous + e, row + e, row + e + 1, previous + e + 1);
                    }
                }
                previous = row;
            }
        }
    }
}

impl Field {
    fn aprons(&self, m: &mut Mesh, i: i32, j: i32) {
        // Keep the corridor directly in front of the high stacks clear.
        // Fans shelter in hollows on the outside of their mineral apron.
        for k in 0..14 {
            let mut g = Rng::new(world::mix(self.key ^ 0x6d6f6c74 ^ k));
            if g.chance(0.32) {
                continue;
            }
            let angle = TAU * (k as f32 + g.sym() * 0.24) / 14.;
            let q = self.chimney + radial(angle) * g.range(8.8, 11.95);
            let delta = q - self.chimney;
            if delta.dot(self.side()).abs() < 2.75 && delta.dot(self.along) < 0. {
                continue;
            }
            if !owned(q, i, j) {
                continue;
            }
            let (p, n) = terrain::bed_contact(q.x, q.z);
            if n.y < 0.69 {
                continue;
            }
            let h = g.range(0.72, 1.48);
            colony(m, p, h, &mut g);
        }
    }
}

// Pillow lava grows in successive shells. Differential cooling pulls the
// glassy skin apart in radial seams and long curved raised ribs.
fn pillow(m: &mut Mesh, spot: Vec3, r: f32, heading: Vec3, g: &mut Rng) {
    let p = spot.with_y(terrain::rock_top(spot.x, spot.z));
    let side = UP.cross(heading);
    let angle = g.range(0., TAU);
    let depth = g.range(0.61, 0.96);
    let aspect = g.range(0.63, 0.93);
    let folds = 4. + g.below(4) as f32;
    let ash = vec3(0.088, 0.112, 0.183).lerp(vec3(0.205, 0.297, 0.395), g.f32());
    let frost = vec3(0.37, 0.585, 0.594).lerp(vec3(0.61, 0.43, 0.29), g.f32());
    let sides = 24u32;
    let rows = 13;
    let mut last = 0;
    for j in 0..rows {
        let v = j as f32 / (rows - 1) as f32;
        let (s, c) = (-0.93 + 2.5 * v).sin_cos();
        let row = m.vtx.len() as u32;
        for i in 0..sides {
            let a = TAU * i as f32 / sides as f32;
            let (b, d) = a.sin_cos();
            let aim = heading * d + side * b;
            let wave = folds * a + angle + 2.56 * v;
            let groove = (wave.cos() * 0.5 + 0.5).powi(4);
            let layer = 0.64 * (22. * v + angle + 2. * d).sin() + 0.36 * (32. * v + 3. * b).sin();
            let rr = r
                * c
                * (0.97 - 0.083 * groove
                    + 0.056 * layer
                    + 0.047 * (2.18 * v + 3. * a + angle).cos());
            let mut q = p
                + (heading * d + side * aspect * b) * rr
                + heading * 0.18 * r * s
                + UP * r * (s * depth + 0.18);
            if j == 0 {
                q.y = q.y.min(terrain::rock_top(q.x, q.z) - 0.07)
            }
            let n = (aim * c + UP * s + heading * 0.11 * layer).normalize_or_zero();
            let edge = ramp(0.36, 0.91, layer) * (1. - groove);
            let tint =
                ash.lerp(frost, 0.28 * ramp(0., 0.91, s) + 0.32 * edge) * (1. - 0.38 * groove);
            let tint = tint.lerp(vec3(0.69, 0.40, 0.117), 0.44 * groove * ramp(0.15, 0.63, s));
            m.v(q, n, tint, BASALT, (0.77 + 0.22 * s) * (1. - 0.39 * groove));
            m.motion([0., 0., r * 0.79, 0.]);
            if j > 0 {
                let next = (i + 1) % sides;
                m.quad(last + i, last + next, row + next, row + i);
            }
        }
        last = row;
    }
    m.block(p + UP * r * 0.18, r * 1.17);
    if r > 0.79 && g.chance(0.42) {
        let root = p + UP * r * (0.18 + depth) + heading * r * 0.18;
        let h = (r * 0.81).clamp(0.62, 1.37);
        colony(m, root, h, g);
    }
}

impl Field {
    fn shelves(&self, m: &mut Mesh, i: i32, j: i32) {
        let side = self.side();
        let front = self.along;
        let mut rng = Rng::new(world::mix(self.key ^ 0xc455));
        // Exposed ribs on alternating sides of the active fracture.
        for k in 0..11 {
            let t = (k as f32 - 5.) * 3.67 + 0.37 * rng.sym();
            let sign = if k % 2 == 0 { 1. } else { -1. };
            let center = self.channel(t) + side * sign * rng.range(4.7, 6.2);
            let mut g = Rng::new(world::mix(self.key ^ 0x64796b65 ^ k));
            let h = g.range(1.17, 5.3);
            let spin = g.f32() * TAU;
            let lean = sign * side * g.range(0.03, 0.58);
            for x in -1..=1 {
                for z in -1..=1 {
                    if x == 0 && z == 0 || g.chance(0.75) {
                        let p = center
                            + side * x as f32 * 0.91
                            + front * (z as f32 * 1.041 + x as f32 * 0.52);
                        let r = g.range(0.49, 0.606);
                        let y = h * g.range(0.39, 1.23);
                        let mut random = Rng::new(g.next_u64());
                        if owned(p, i, j) {
                            spine(m, p, r, y, spin, lean, true, &mut random);
                        }
                    }
                }
            }
        }
        // The cooled field is shaped by a different eruption. A folded organ
        // pipe cliff backs a low, asymmetric horseshoe of blue lava pillows.
        let dir = if rng.chance(0.5) { -1. } else { 1. };
        let high = rng.range(5.6, 8.3);
        for k in 0..3 {
            let scale = [1., 0.69, 0.47][k];
            let aim = match k {
                0 => side * dir,
                1 => -side * dir,
                _ => front,
            };
            let right = UP.cross(aim);
            let r = [0.82, 0.64, 0.71][k];
            let center = self.dormant + aim * [7.25, 8.2, 10.4][k] + right * rng.range(-1.8, 2.2);
            let spin = rng.range(0., TAU);
            let lean = aim * (0.38 + 0.32 * self.turn) + right * self.bend * 0.21;
            for z in -3..=3 {
                let t = z as f32;
                let flank = (1. - (0.22 * t + 0.56 * self.turn).powi(2)).max(0.27);
                let strength = flank * rng.range(0.77, 1.11);
                for x in -1..=1 {
                    let u = x as f32;
                    let p = center
                        + aim * r * (1.49 * u - 0.25 * (1.34 * t + self.phase).cos())
                        + right * r * (1.73 * t + u * 0.866);
                    let h = high * scale * strength * rng.range(0.72, 1.15) * (1. + u * 0.31);
                    let mut random = Rng::new(rng.next_u64());
                    if owned(p, i, j) {
                        spine(m, p, r, h, spin, lean, false, &mut random)
                    }
                }
            }
        }
        for k in 0..22 {
            let a = TAU * (k as f32 + 0.31 * rng.sym()) / 22.;
            let radius = rng.range(3.7, 12.);
            let drift = side * a.sin() + front * a.cos();
            let p = self.dormant + drift * radius;
            if (p - self.dormant).dot(side).abs() < 3.1 && (p - self.dormant).dot(front) < 3.2 {
                continue;
            }
            let width = rng.range(0.97, 2.35);
            let direction = (drift + front * 0.52).normalize();
            for jolt in 0..=rng.below(5) + 3 {
                let offset = radial(2.4 * jolt as f32) * width * (jolt as f32).sqrt() * 0.56;
                let q = p + offset;
                let r = width * rng.range(0.79, 1.07) / (1. + 0.23 * jolt as f32);
                let mut g = Rng::new(rng.next_u64());
                if (q - self.dormant).dot(side).abs() < 1.84 + r
                    && (q - self.dormant).dot(front) < 2.7 + r
                {
                    continue;
                }
                if owned(q, i, j) {
                    pillow(m, q, r, direction, &mut g)
                }
            }
        }
    }
}

pub(in crate::island) fn populate(m: &mut Mesh, i: i32, j: i32) {
    let seed = world::active().seed;
    let mid = vec3((64 * i + 32) as f32, 0., (64 * j + 32) as f32);
    for d in fields(seed) {
        if (d.fissure - mid).abs().max_element() > 91. {
            continue;
        }
        let before = m.vtx.len();
        d.shelves(m, i, j);
        d.aprons(m, i, j);
        if (d.fissure - mid).abs().max_element() < 64. {
            d.tephra(m, i, j);
            terrain::visit_faces(i, j, |face, n| {
                let p = (face[0] + face[1] + face[2]) / 3. - d.fissure;
                let z = p.dot(d.along);
                if z.abs() > 27. || (p.dot(d.side()) - d.offset(z)).abs() > 8.7 {
                    return;
                }
                d.sheet(m, face, n, 2);
            });
        }
        if before < m.vtx.len() && std::env::var_os("MOONVEIL_EMBER_LOG").is_some() {
            eprintln!(
                "Ember field {} tile {i} {j} verts {}",
                d.key,
                m.vtx.len() - before
            );
        }
    }
}
