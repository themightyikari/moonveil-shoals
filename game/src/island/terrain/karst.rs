//! One manifold for the intersecting roofs and skylights. Clip both skins
//! against the same contours; a wall reuses the two rims of the opening.
use super::*;
use crate::island::karst as plan;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Sample {
    u: f32,
    v: f32,
    distance: f32,
    top: u32,
}
const COLS: usize = 146;
const ROWS: usize = 211;
const STEP: f32 = 0.4;
const LAYERS: usize = 12;
type Rim = [u32; LAYERS + 1];
impl Field {
    // The lower surface drops into the banks on both sides. The upper one
    // stays gently graded where the roof is accessible from the hillside.
    fn limestone(&mut self, m: Island, u: f32, v: f32) -> u32 {
        let top = self.v.len() as u32;
        let seed = self.geo.salt;
        let edge = plan::roof(m, u, v);
        let sea = (v - m.stream(u)).abs();
        let ribs = noise(u, v, 2.4, seed) + 0.34 * noise(u, v, 0.78, seed ^ 45);
        let pores = noise(u, v, 0.41, seed ^ 871);
        let underside = plan::ceiling(m, u, v) + ribs * 0.45 + pores * 0.17;
        let weather = 1.41 * strata(u, v, 9., seed ^ 194) + 0.55 * ribs;
        let summit = 13.6
            + weather
            + (0.24 * u + 0.17 * v).cos() * 0.82
            + 2.4 * ramp(12., 18., v.abs()) * ramp(33., 25., v.abs())
            - 1.33 * ramp(3., 0., edge)
            - 4.0 * ramp(9., 1., sea) * ramp(27., 17., u);
        let mut crest = summit.max(underside + 2.3);
        if self.geo.generator >= 9 && u < 24. {
            crest = lerp(
                plan::crown(m, u, v, edge, underside, weather),
                crest,
                ramp(14., 24., u),
            );
        }
        let moss = ramp(-0.57, 0.78, noise(u, v, 3.6, seed ^ 114) - 0.28 * ribs);
        let sun = vec3(0.6, 0.55, 0.43).lerp(vec3(0.24, 0.39, 0.15), moss);
        let stain = vec3(0.58, 0.48, 0.36).lerp(vec3(0.31, 0.41, 0.38), ramp(10., 2., sea));
        self.push(
            m.point(u, v, crest),
            sun * (0.94 + 0.09 * pores),
            ROCK,
            0.96,
        );
        self.push(
            m.point(u, v, underside),
            stain * (0.96 + 0.12 * ribs + 0.042 * pores),
            ROCK,
            0.56 + 0.28 * ramp(5., 0., edge) + 0.08 * ribs,
        );
        top
    }
    // Build an edge at most once, regardless of which of the two incident
    // triangles crossed the contour first. The clipping polygon can be
    // either a triangle or a split quadrilateral.
    fn cave_rim(&mut self, m: Island, a: Sample, b: Sample) -> Rim {
        let t = (a.distance / (a.distance - b.distance)).clamp(0.015, 0.985);
        let u = lerp(a.u, b.u, t);
        let v = lerp(a.v, b.v, t);
        let top = self.limestone(m, u, v);
        let high = self.v[top as usize].p.y;
        let low = self.v[top as usize + 1].p.y;
        std::array::from_fn(|layer| {
            if layer == 0 {
                return top;
            }
            if layer == LAYERS {
                return top + 1;
            }
            let t = layer as f32 / LAYERS as f32;
            let y = lerp(high, low, t);
            // Offset each ring continuously. A shared lateral displacement
            // keeps the two sides of a prominent lip joined at the corner.
            let bulge = (t * std::f32::consts::PI).sin();
            let fault = u * 0.19 + v * 0.16 + m.phase;
            let tilt = y + 0.27 * fault.sin() + 0.14 * v;
            let seam = (tilt * 3.71).sin();
            let chisel = noise(u + v, tilt, 1.6, self.geo.salt);
            let du = (0.39 * (fault + 2. * t).cos() + 0.13 * seam + 0.11 * chisel) * bulge;
            let dv = (0.46 * (fault + 1.25 * t).sin() + 0.17 * seam + 0.14 * chisel) * bulge;
            let damp = ramp(9., 1., y);
            let ochre = vec3(0.66, 0.54, 0.36).lerp(vec3(0.23, 0.31, 0.27), damp);
            let growth = ramp(-0.16, 0.79, chisel + 0.48 - 1.15 * t);
            let color = ochre.lerp(vec3(0.21, 0.35, 0.11), growth * 0.85)
                * (0.93 + 0.14 * chisel + 0.07 * seam);
            let id = self.v.len() as u32;
            self.push(
                m.point(u + du, v + dv, y),
                color,
                ROCK,
                0.93 - 0.3 * t + 0.08 * seam,
            );
            id
        })
    }
    fn cave_face(
        &mut self,
        m: Island,
        samples: &[Sample],
        edges: &mut BTreeMap<(usize, usize), Rim>,
        tri: [usize; 3],
    ) {
        let count = tri.iter().filter(|&&i| samples[i].distance >= 0.).count();
        if count == 0 {
            return;
        }
        let mut face = [0u32; 4];
        let mut n = 0;
        if count == 3 {
            for i in tri {
                face[n] = samples[i].top;
                n += 1;
            }
        } else {
            let mut exit = [0u32; LAYERS + 1];
            let mut entry = exit;
            for j in 0..3 {
                let i = tri[j];
                let k = tri[(j + 1) % 3];
                let inside = samples[i].distance >= 0.;
                if inside {
                    face[n] = samples[i].top;
                    n += 1;
                }
                if inside != (samples[k].distance >= 0.) {
                    let key = (i.min(k), i.max(k));
                    let rim = *edges
                        .entry(key)
                        .or_insert_with(|| self.cave_rim(m, samples[key.0], samples[key.1]));
                    face[n] = rim[0];
                    n += 1;
                    if inside {
                        exit = rim;
                    } else {
                        entry = rim;
                    }
                }
            }
            for i in 0..LAYERS {
                self.quad(exit[i], exit[i + 1], entry[i + 1], entry[i]);
            }
        }
        for i in 2..n {
            self.face(face[0], face[i - 1], face[i]);
            self.face(face[0] + 1, face[i] + 1, face[i - 1] + 1);
        }
    }

    // Stalactites follow seams visible on the same limestone ceilings. Cast
    // straight up to the actual lower triangles, even near a skylight lip.
    // Record the original triangle limit so later teeth cannot root on a tip.
    fn curtains(&mut self, m: Island, first: u32) {
        let end = self.t.len() as u32;
        for vein in 0..if self.geo.generator >= 9 { 168 } else { 116 } {
            let mut g = Rng::new(key(m.seed, 0x4452495053544f4e, m.id as i32, vein, 0));
            let (u, v) = if vein >= 116 {
                let v = g.range(-33., 22.) * if m.id == 0 { 1. } else { -1. };
                (plan::west_axis(m, v) + g.sym() * 4.58, v)
            } else if vein % 3 == 0 {
                let x = g.range(18., m.rim);
                (x, m.stream(x) + g.sym() * 6.95)
            } else {
                let v = g.sym() * 36.;
                (plan::axis(m, v) + g.sym() * 6.8, v)
            };
            let dir = g.f32() * TAU;
            for i in 0..g.below(5) + 2 {
                let u = u + dir.cos() * i as f32 * 0.38 + g.sym() * 0.2;
                let v = v + dir.sin() * i as f32 * 0.38 + g.sym() * 0.2;
                if plan::roof(m, u, v) < 0.92 {
                    continue;
                }
                let p = m.point(u, v, 0.);
                let Some(y) = self.intersection(p.x, p.z, first, end, -1.) else {
                    continue;
                };
                let floor = self.sample(p.x, p.z, self.ground_end);
                let shrine = (v.abs() - 25.).abs() < 5.2 && (u - plan::axis(m, v)).abs() < 6.45;
                let landing = (u - 40.5).abs() < 2.6 && (v - m.stream(u)).abs() < 6.5;
                let buffer = if shrine {
                    9.35
                } else if landing {
                    5.9
                } else {
                    4.6
                };
                // Keep a second storey above the dry paths and leave the
                // lanterns and broken lintels readable from the landing.
                let available = (y - buffer).min(y - floor - 4.4);
                let length = (g.range(0.66, 3.32) / (1. + 0.23 * i as f32)).min(available);
                if length < 0.35 {
                    continue;
                }
                let root = p.with_y(y + 0.48);
                let radius = (length * g.range(0.13, 0.27)).min(0.69);
                let color = vec3(0.60, 0.51, 0.35).lerp(vec3(0.65, 0.73, 0.65), g.f32());
                let phase = g.f32() * TAU;
                let base = self.v.len() as u32;
                const SIDES: u32 = 9;
                const RINGS: u32 = 8;
                for i in 0..=RINGS {
                    let t = i as f32 / RINGS as f32;
                    let r = radius
                        * ((1. - t).powf(1.6) + 0.24 * (1. - t) + 0.023)
                        * (1. + 0.052 * (phase + t * 17.).cos());
                    for j in 0..SIDES {
                        let a = (TAU * j as f32 / SIDES as f32) + phase;
                        let tooth =
                            r * (1. + 0.147 * (a * 4. + t * 2.).sin() + 0.101 * (a * 3. - t).cos());
                        let point =
                            root + vec3(tooth * a.cos(), -(length + 0.48) * t, tooth * a.sin());
                        let band = (0.81 + 0.23 * t + 0.085 * (t * 24. + phase).sin())
                            * (0.96 + 0.08 * (a * 3. - t).cos());
                        self.push(point, color * band, ROCK, 0.59 + t * 0.39)
                    }
                }
                for j in 0..SIDES {
                    let a = base + j;
                    let b = base + (j + 1) % SIDES;
                    for i in 0..RINGS {
                        let k = i * SIDES;
                        self.quad(a + k, b + k, b + k + SIDES, a + k + SIDES);
                    }
                    if j > 0 && j + 1 < SIDES {
                        let k = RINGS * SIDES;
                        self.face(base, b, a);
                        self.face(base + k, a + k, b + k);
                    }
                }
            }
        }
    }

    // A rising sequence of clockwise rings. Close both ends and orient the
    // sides outwards so the same surfaces work for shadows and camera rays.
    fn close_spire(&mut self, first: u32, sides: u32) {
        let last = self.v.len() as u32 - sides;
        for i in 0..sides {
            let j = (i + 1) % sides;
            if i > 0 && j > 0 {
                self.face(first, first + i, first + j);
                self.face(last, last + j, last + i);
            }
            let mut k = first;
            while k < last {
                self.quad(k + i, k + i + sides, k + j + sides, k + j);
                k += sides;
            }
        }
    }

    fn quartz_bed(&mut self, base: Vec3, face: Vec3, height: f32, tint: Vec3, g: &mut Rng) {
        let side = Vec3::Y.cross(face);
        let spread = (height * 0.47).min(1.57);
        let count = 7 + (height * 5.) as usize;
        let spin = g.f32() * TAU;
        for i in 0..count {
            let d = (i as f32 / count as f32).sqrt();
            let (s, c) = (spin + 2.39996 * i as f32 + 0.24 * g.sym()).sin_cos();
            let p = base + (side * c * spread + face * (0.25 + 0.35 * s)) * d;
            let foot = self.sample(p.x, p.z, self.ground_end);
            if (foot - base.y).abs() > 1.35 {
                continue;
            }
            // Short parallel intergrowths at the root, much larger
            // colour-zoned points overhanging them from the back.
            let length = (1. - 0.72 * d) * height * if i == 0 { 1. } else { g.range(0.65, 1.07) };
            let thick = (length * g.range(0.115, 0.21)).clamp(0.07, 0.54);
            let root = p.with_y(foot - 0.26 - thick);
            let axis = Vec3::Y * (length + 0.26 + thick)
                + side * (0.63 * d * c + g.sym() * 0.21) * length.min(1.77)
                + face * (0.22 + 0.26 * s).max(0.1) * length.min(1.42);
            let first = self.v.len() as u32;
            let phase = TAU * g.f32();
            let cut = if g.chance(0.19) { 0.92 } else { 0.74 };
            let facet = tint.lerp(vec3(0.45, 0.87, 1.), g.range(0.01, 0.34));
            let tip = facet.lerp(vec3(0.94, 1., 0.98), g.range(0.24, 0.5));
            // A narrow facet at each corner leaves the prism walls flat
            // even with smoothed mesh normals. Chips break up the crown.
            for (row, (t, r, color)) in [
                (0., 1.19, facet * 0.13),
                (0.44, 1., facet * 0.65),
                (cut, 0.98, facet * 1.18),
                (cut + 0.025, 0.95, tip * 1.14),
                (1., if cut > 0.8 { 0.49 } else { 0.061 }, tip * 1.36),
            ]
            .into_iter()
            .enumerate()
            {
                for j in 0..12 {
                    let a =
                        phase + (j / 2) as f32 * TAU / 6. + if j % 2 == 0 { -0.061 } else { 0.061 };
                    let ray = vec3(a.cos(), 0., a.sin());
                    let chip = (a * 2. + phase).sin();
                    let t = t + if row == 2 || row == 3 {
                        chip * 0.024
                    } else {
                        0.
                    };
                    let band = 0.88 + 0.21 * (a * 1.94 - phase).sin() + 0.12 * (a * 3.).cos();
                    self.push(
                        root + axis * t + ray * r * thick,
                        color * band,
                        63.,
                        0.49 + 0.5 * t,
                    );
                }
            }
            self.close_spire(first, 12);
        }
    }

    // Shelf fungi grow out from a succession of ledges on the actual wall.
    // Scalloped margins, coloured growth rings and pale undersides keep the
    // terraces legible as the swimmer drops below the landing.
    fn bracket(&mut self, p: Vec3, face: Vec3, size: f32, color: Vec3, g: &mut Rng) {
        let side = Vec3::Y.cross(face);
        let cap = self.v.len() as u32;
        let phase = g.f32() * TAU;
        let slope = g.sym() * 0.13;
        let living = self.geo.generator >= 10;
        let color = if living {
            color * (0.94 + 0.27 * (p.y * 5.3 + phase).cos())
        } else {
            color
        };
        let sides = if living { 38 } else { 18 };
        let pale = color.lerp(vec3(1., 0.95, 0.55), 0.59);
        for (radius, level, tint) in [
            (0.08, -0.21, color * 0.22),
            (0.76, -0.087, pale * 0.57),
            (0.96, -0.024, pale * 1.02),
            (1., 0.012, pale * 1.52),
            (0.96, 0.056, color * 1.22),
            (0.85, 0.069, color * 0.61),
            (0.76, 0.105, color * 0.89),
            (0.71, 0.11, color * 0.42),
            (0.49, 0.17, color * 0.66),
            (0.32, 0.22, color * 0.29),
            (0.07, 0.26, color * 0.18),
        ] {
            for j in 0..sides {
                let a = j as f32 * TAU / sides as f32;
                let (s, c) = a.sin_cos();
                let wave = (5. * a + phase).sin() + 0.61 * (a * 7. + phase * 1.6).sin();
                let x = radius * c * (1. + 0.12 * s + 0.071 * wave);
                let z = radius * s * (0.75 + 0.062 * wave);
                let h = level + x * slope + radius * radius * (0.062 * wave - 0.13 * s);
                let pos = p + size * (x * side + (0.21 + z) * face + Vec3::Y * h);
                // Fungi need a matte growth rim. Quartz, on material 63, has
                // reflective white inclusions that used to cross every cap.
                if living {
                    self.push(pos, tint * (0.91 + 0.105 * wave), 99., 0.58 + 0.41 * radius);
                } else {
                    self.push(pos, tint * (0.94 + 0.09 * wave), 63., 0.76 + 0.15 * s);
                }
            }
        }
        self.close_spire(cap, sides);
    }

    fn gallery_roots(&mut self, top: Vec3, face: Vec3, length: f32, g: &mut Rng) {
        let side = Vec3::Y.cross(face);
        for i in 0..6 {
            let size = length * if i == 0 { 1. } else { g.range(0.39, 0.95) };
            let angle = TAU * g.f32();
            let width = if i == 0 { 0.091 } else { g.range(0.023, 0.055) };
            let stem = self.v.len() as u32;
            let anchor = top + Vec3::Y * 0.5;
            for j in 0..=12 {
                let t = (12 - j) as f32 / 12.;
                let taper = (1. - t).powf(0.74);
                let a = angle + 6. * t;
                let span = if i == 0 { 0. } else { 0.44 };
                let p = anchor - Vec3::Y * t * (size + 0.5)
                    + face * t * (0.19 * a.sin() + 0.24)
                    + side * (t * 0.31 * (a * 1.7).cos() + span * angle.cos() * ramp(0., 0.4, t));
                for k in 0..5 {
                    let (s, c) = (k as f32 * TAU / 5. + angle + t).sin_cos();
                    let r = width * (0.096 + 0.96 * taper + 0.35 * taper.powi(6));
                    let col = vec3(0.33, 0.19, 0.079).lerp(vec3(0.52, 0.72, 0.19), t * t);
                    self.push(p + vec3(c, 0., s) * r, col * (0.93 + 0.21 * s), 4., 0.81);
                }
            }
            self.close_spire(stem, 5);
        }
    }

    fn deposits(&mut self, m: Island, first: u32, end: u32) {
        let hand = if m.id == 0 { 1. } else { -1. };
        let frost = if m.id == 0 {
            vec3(0.08, 0.71, 0.88)
        } else {
            vec3(0.95, 0.49, 0.095)
        };
        let dark = if m.id == 0 {
            vec3(0.33, 0.145, 0.92)
        } else {
            vec3(0.81, 0.127, 0.40)
        };
        let caps = if m.id == 0 {
            vec3(1., 0.31, 0.051)
        } else {
            vec3(0.094, 0.96, 0.59)
        };
        // Search from the walking lines toward the walls. Each site can
        // move by metres along the bed as the ceiling and pier meander.
        // The last pair of values is crystal size and fan count.
        let mut sites = vec![
            (46.7, 21., 1., 0.48, 3.61, 4),
            (46.2, 21., 0.15, 1., 1.62, 5),
            (46.7, 18.5, 1., 0.0, 1.54, 6),
            (46.7, 15.5, -1., 0.0, 1.72, 4),
            (46.7, 13.5, 1., 0.12, 0.92, 6),
            (46.7, 11.8, -1., 0., 1.17, 3),
            (42.1, 21., 0.0, 1., 1.22, 4),
            (41.6, 21., 0.0, -1., 1.66, 3),
        ];
        for d in [-1., 1.] {
            for side in [-1., 1.] {
                for (v, h, n) in [(15.7, 1.19, 5), (29.47, 2.53, 3), (34.8, 0.81, 4)] {
                    let w = v * d;
                    sites.push((plan::axis(m, w * hand), w, side, 0., h, n));
                }
            }
            let w = -22.1;
            sites.push((plan::axis(m, w * hand), w, d, 0., 1.86, 6));
        }
        if self.geo.generator >= 9 {
            // A small group of cool points around each sunshaft. Follow
            // seams up the ramp into warmer bands of bracket fungi.
            for (d, side, h, n) in [
                (18.2, -1., 2.11, 5),
                (15.4, 1., 2.47, 4),
                (10.8, -1., 1.9, 6),
                (9.15, 1., 1.62, 3),
                (-10.6, 1., 2.19, 6),
                (-15.1, 1., 2.73, 4),
                (-17.5, -1., 1.88, 3),
                (-22.8, 1., 3.46, 7),
                (-24.4, -1., 1.25, 6),
                (-27.2, 1., 1.76, 5),
                (-31.4, -1., 2.26, 4),
            ] {
                sites.push((plan::west_axis(m, hand * d), d, side, 0., h, n));
            }
        }
        if m.cave != 0 {
            let (x, z) = plan::transept(m);
            let bank = if x < 32. { -1. } else { 1. };
            // The corners of the new galleries get their own mineral
            // deposits. Follow the generated wall and keep the entrance open.
            for (u, v) in [
                (x, z * hand),
                (x + bank * 0.61, z * hand - 2.62),
                (x, z * hand + 2.18),
            ] {
                sites.push((u, v, bank, 0., 2.56, 5));
            }
            for edge in [-1., 1.] {
                sites.push((x, z * hand, 0., edge, 1.74, 4));
                if m.cave & 7 == 3 {
                    sites.push((47., -18.6, 1., edge * 0.71, 2.1, 5));
                }
            }
            for address in sites.iter_mut().take(6) {
                address.0 = plan::return_axis(m, address.1 * hand);
            }
        }
        for (site, (u, v, a, b, h, n)) in sites.into_iter().enumerate() {
            let mut g = Rng::new(key(m.seed, 0x4d494e4552414c53, m.id as i32, site as i32, 0));
            let out = (m.a * a + m.b * (b * hand)).normalize();
            let axis = m.point(u, v * hand, 0.);
            let side = Vec3::Y.cross(out);
            let wall = |field: &Field, origin: Vec3, y: f32| -> Option<Vec3> {
                // Use the same triangles as walking. Subdivide the first
                // crossing to keep the shelf embedded on steep cave walls.
                let mut t = 0.;
                while t < 10.5 {
                    t += 0.35;
                    let p = origin + out * t;
                    if field.sample(p.x, p.z, field.ground_end) < y {
                        continue;
                    }
                    if t < 2.65 {
                        return None;
                    }
                    let mut lo = t - 0.35;
                    for _ in 0..6 {
                        let mid = (lo + t) * 0.5;
                        let q = origin + out * mid;
                        if field.sample(q.x, q.z, field.ground_end) < y {
                            lo = mid
                        } else {
                            t = mid
                        }
                    }
                    return Some((origin + out * t).with_y(y));
                }
                None
            };
            // The woodland doors sit higher than the hall. Keep their
            // ledges relative to the local grade as the trail climbs.
            let floor = self.sample(axis.x, axis.z, self.ground_end).max(2.);
            let Some(ledge) = wall(self, axis, floor + 0.86) else {
                continue;
            };
            let (x, z) = m.local(ledge);
            if plan::roof(m, x, z) < 0.2 {
                continue;
            }
            let offset = (ledge - axis).dot(out);
            let p = axis + out * (offset - 0.59).max(2.68);
            let y = self.sample(p.x, p.z, self.ground_end);
            let Some(high) = self.intersection(p.x, p.z, first, end, -1.) else {
                continue;
            };
            let height = (h * g.range(0.89, 1.08)).min(high - y - 0.59);
            if height > 0.48 && (self.geo.generator < 10 || (u > 39. || (u > 0. && site % 3 == 1)))
            {
                let tint = frost.lerp(dark, if site == 0 { 0.16 } else { g.f32() });
                self.quartz_bed(p.with_y(y), -out, height, tint, &mut g);
            }
            let shift = if g.chance(0.5) { 1. } else { -1. };
            let margin = (h * 0.48).min(1.4);
            let mut tier = floor + if site < 8 { 0.41 } else { 0.65 };
            for i in 0..n {
                let shift = shift * (margin + g.sym() * 0.58 + 0.27 * (i as f32 * 1.43).sin());
                let q = wall(self, axis + side * shift, tier);
                let size = g.range(0.47, 0.97) * (1.01 - i as f32 * 0.071);
                tier += size * g.range(0.49, 0.87);
                let Some(root) = q else { continue };
                let Some(lid) = self.intersection(root.x, root.z, first, end, -1.) else {
                    continue;
                };
                if lid - root.y < 0.54 {
                    continue;
                }
                let tint = if self.geo.generator >= 10 {
                    if u < 0. {
                        vec3(0.49, 0.26, 0.11)
                    } else if v < 0. {
                        vec3(0.77, 0.32, 0.07)
                    } else {
                        vec3(0.21, 0.51, 0.32)
                    }
                } else {
                    caps.lerp(frost, g.f32() * 0.15)
                };
                self.bracket(root, -out, size, tint, &mut g);
            }
            // Suspend curtains of adventitious roots over the wall,
            // leaving both the dry path and the flooded crossing clear.
            let p = axis + out * (offset - 1.18).max(2.12) + side * g.sym() * 0.88;
            let Some(ceiling) = self.intersection(p.x, p.z, first, end, -1.) else {
                continue;
            };
            let low = self.sample(p.x, p.z, self.ground_end) + 3.26;
            let length = (ceiling - low).min(g.range(2.07, 4.92));
            if length > 1.21 {
                self.gallery_roots(p.with_y(ceiling), -out, length, &mut g);
            }
        }
    }

    pub(super) fn galleries(&mut self, m: Island) {
        let first = self.t.len() as u32;
        let old = self.v.len() as u32;
        let (cols, left) = if self.geo.generator >= 9 {
            (341usize, -68.)
        } else {
            (COLS, 10.)
        };
        let mut samples = Vec::with_capacity(cols * ROWS);
        for j in 0..ROWS {
            let v = (j as f32 - 105.) * STEP;
            for i in 0..cols {
                let u = left + i as f32 * STEP;
                let distance = plan::roof(m, u, v);
                let top = if distance >= 0. {
                    self.limestone(m, u, v)
                } else {
                    u32::MAX
                };
                samples.push(Sample {
                    u,
                    v,
                    distance,
                    top,
                });
            }
        }
        let mut edges = BTreeMap::new();
        for j in 1..ROWS {
            for i in 1..cols {
                let k = j * cols + i;
                let a = k - cols - 1;
                self.cave_face(m, &samples, &mut edges, [a, k - 1, k]);
                self.cave_face(m, &samples, &mut edges, [a, k, k - cols]);
            }
        }
        let end = self.t.len() as u32;
        self.curtains(m, first);
        self.deposits(m, first, end);
        self.finish(old);
    }
}

#[test]
fn contour_stays_inside_roof_mesh() {
    // A cut through the edge of the grid would leave an open roof and
    // invalidate the winding test for a camera below that part of the cave.
    for seed in 0..32 {
        for m in islands(seed) {
            let (cols, left) = if crate::island::world::active().generator >= 9 {
                (341, -68.)
            } else {
                (COLS, 10.)
            };
            for i in 0..cols {
                for j in [0, ROWS - 1] {
                    assert!(plan::roof(m, left + i as f32 * STEP, (j as f32 - 105.) * STEP) < 0.);
                }
            }
            for j in 0..ROWS {
                for i in [0, cols - 1] {
                    assert!(plan::roof(m, left + i as f32 * STEP, (j as f32 - 105.) * STEP) < 0.);
                }
            }
        }
    }
}
