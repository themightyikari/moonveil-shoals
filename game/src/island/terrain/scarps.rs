//! Coastal erosion exposes beds of unequal hardness. Clusters grow out
//! of the measured wall, and their contacts use the same closed triangles.
use super::*;

impl Field {
    pub(super) fn shore_scarps(&mut self) {
        let mut clusters = 0;
        let salt = self.geo.noise_seed(2917);
        // Pick exposed surfaces, not a ring around a notional shoreline.
        // Leave the interiors, trail anchors and channel mouths clear.
        let mut used: Vec<(Vec3, f32)> = Vec::new();
        let mut order: Vec<_> = self.v[..self.shelf_vertices]
            .iter()
            .enumerate()
            .filter(|(_, v)| v.p.y > (if self.geo.generator>=11 {3.65}else{0.4}) && v.n.y < 0.73)
            .map(|(i, _)| (crate::island::world::mix(i as u64 ^ self.geo.seed), i))
            .collect();
        order.sort_unstable();
        for (hash, i) in order {
            let vtx = &self.v[i];
            let p = vtx.p;
            let n = vtx.n;
            let mut r = Rng::new(hash);
            let mut exposed = false;
            if let Some(m) = atoll::near(self.geo.seed, p.x, p.z) {
                let (u, v) = m.local(p);
                if u.abs() < 12.
                    || (v - m.stream(u)).abs() < 15.
                    || u.hypot(v) < 46.
                    || upland::reserve(m, u, v)
                    || (u < -40. && v * upland::anchor(m, 2).z.signum() > 8. && u.hypot(v) > 64.)
                {
                    continue;
                }
                exposed = true;
            } else if p.y < 1.8 || p.x.abs().max(p.z.abs()) < 96. || p.x.abs().max(p.z.abs()) > 247.
            {
                continue;
            }
            let hard = noise(p.x + p.y * 0.31, p.z, 16., salt);
            let sheer = ramp(0.75, 0.21, n.y);
            let faults = noise(p.x, p.z + 0.5 * p.y, 8., salt ^ 77);
            if hard + sheer * 0.36 + faults * 0.32 < 0.075 {
                continue;
            }
            let size = r.range(0.82, 1.86) * (0.87 + sheer * 0.91);
            if self.overlaps_town(p, Vec3::splat(size * 3.)) || self
                .necropolis
                .iter()
                .any(|site| site.guard_radius(p, size * 3.))
            {
                continue;
            }
            if used
                .iter()
                .any(|(q, s)| p.distance_squared(*q) < ((size + *s) * 1.34).powi(2))
            {
                continue;
            }
            let out = n.with_y(0.).normalize_or_zero();
            if out.length_squared() < 0.9 {
                continue;
            }
            let along = out.cross(Vec3::Y);
            let tilt = r.sym() * 0.22;
            let front = (out + along * r.sym() * 0.36).normalize();
            let grain = noise(p.x, p.z, 27., salt ^ 0xdb);
            let rock = vec3(0.33, 0.34, 0.36).lerp(
                vec3(0.68, 0.59, 0.46),
                (0.52 + 0.61 * grain + 0.12 * r.sym()).clamp(0., 1.),
            );
            let h = size * (0.73 + 0.91 * sheer) * r.range(0.68, 1.47);
            let flat = grain + faults * 0.66 < 0.07;
            let center = p - out * size * 0.26;
            let wall = vec3(size * r.range(0.85, 1.55), h, size * r.range(0.38, 0.68));
            // Recheck the actual footprint. Weathered slivers beside a trail
            // are fine, but never send solid overhangs over a visitor's head.
            if exposed {
                if let Some(m) = atoll::near(self.geo.seed, p.x, p.z) {
                    let mut clear = true;
                    let point = Vec3::new(m.local(p).0, 0., m.local(p).1);
                    for path in 0..9 {
                        let nodes = upland::trail(m, path);
                        for ab in nodes.windows(2) {
                            let q = point - ab[0].with_y(0.);
                            let d = (ab[1] - ab[0]).with_y(0.);
                            let t = (q.dot(d) / d.length_squared().max(1e-6_f32)).clamp(0., 1.);
                            if (q - d * t).length_squared() < (size * 1.77 + 2.2).max(8.).powi(2) {
                                clear = false;
                                break;
                            }
                        }
                        if !clear {
                            break;
                        }
                    }
                    if !clear {
                        continue;
                    }
                    for j in 0..12 {
                        let a = TAU * j as f32 / 12.;
                        let (u, v) = m.local(
                            p + along * (a.cos() * size * 1.74) + out * (a.sin() * size * 1.21),
                        );
                        if upland::reserve(m, u, v)
                            || u.abs() < 10.5
                            || (v - m.stream(u)).abs() < 12.5
                        {
                            clear = false;
                            break;
                        }
                    }
                    if !clear {
                        continue;
                    }
                }
            }
            used.push((p, size));
            self.ground_contact(p, vec3(size, h, size) * 0.95);
            let count = if flat {
                3
            } else if r.chance(0.53) {
                1
            } else {
                2
            };
            for layer in 0..count {
                let k = (layer as f32 + 0.5) / count as f32;
                let offset = (k - 0.5) * 1.78 * h;
                let c = center + Vec3::Y * offset + along * (size * r.sym() * 0.17)
                    - out * offset * (n.y * 0.52);
                let rad = wall
                    * vec3(
                        r.range(0.76, 1.12),
                        1.23 / count as f32,
                        r.range(0.81, 1.22),
                    );
                self.bed_block(c, front, rad, tilt, rock * r.range(0.85, 1.10), &mut r);
            }
            // Broken ribs and detachable talus along the neighboring ledge.
            for j in 0..3 + r.below(3) {
                let side = if j % 2 == 0 { 1. } else { -1. };
                let q = p
                    + along * (size * side * r.range(0.43, 1.14))
                    + out * size * r.range(0.06, 0.78);
                let y = self.sample(q.x, q.z, self.ground_end);
                if y < -1.75 || (y - p.y).abs() > h * 1.59 {
                    continue;
                }
                let w = size * r.range(0.16, 0.47);
                let rad = vec3(
                    w * r.range(0.76, 1.47),
                    w * r.range(0.6, 2.22),
                    w * r.range(0.61, 1.13),
                );
                let first = self.v.len() as u32;
                self.bed_block(
                    q.with_y(y),
                    front,
                    rad,
                    tilt + r.sym() * 0.23,
                    rock * r.range(0.74, 1.17),
                    &mut r,
                );
                self.quarry_block(first, q.with_y(y), rad);
            }
            clusters += 1;
        }
        eprintln!("Coastal outcrops {clusters}");
    }

    fn bed_block(
        &mut self,
        center: Vec3,
        front: Vec3,
        radii: Vec3,
        tilt: f32,
        rock: Vec3,
        r: &mut Rng,
    ) {
        let side = front.cross(Vec3::Y);
        let start = self.v.len() as u32;
        let phase = r.f32() * TAU;
        let slant = r.sym() * 0.23;
        let mut shape = [(0., 0., 0.); 16];
        for (i, d) in shape.iter_mut().enumerate() {
            let a = (i as f32 + 0.24 * r.sym()) * TAU / 16.;
            let (b, a) = a.sin_cos();
            let chip = r.range(0.84, 1.10);
            *d = (
                a.abs().powf(0.51) * a.signum() * chip,
                b.abs().powf(0.54) * b.signum() * chip,
                r.sym(),
            );
        }
        let profile = [
            (-1., 0.51),
            (-0.85, 0.88),
            (-0.59, 1.),
            (-0.12, 0.99),
            (0.13, 0.91),
            (0.24, 1.),
            (0.71, 0.94),
            (0.93, 0.79),
            (1., 0.52),
        ];
        for (row, (y, width)) in profile.into_iter().enumerate() {
            for (j, &(a, b, q)) in shape.iter().enumerate() {
                let f = 1. + 0.057 * (phase + 2.7 * a + 1.86 * y + q).sin() + r.sym() * 0.028;
                let u = a * width * f + y * slant;
                let v = b * width * f - y * 0.103;
                let h = y + u * tilt - v * 0.089 + q * 0.061 + 0.024 * r.sym();
                let p = center + side * u * radii.x + front * v * radii.z + Vec3::Y * h * radii.y;
                let top = ramp(0.69, 1.06, y + 0.17 * q) * ramp(0.4, 3.5, p.y);
                let c = rock.lerp(vec3(0.27, 0.345, 0.146), top * 0.72);
                let ao = (0.69 + 0.26 * ramp(-1., 0., y) + 0.039 * q)
                    * (if row == 4 { 0.74 } else { 1. });
                self.push(p, c * (1. + q * 0.091), ROCK, ao);
                if row > 0 {
                    let k = start + (row as u32 - 1) * 16;
                    let l = k + j as u32;
                    if j > 0 {
                        self.quad(l - 1, l, l + 16, l + 15);
                    }
                    if j == 15 {
                        self.quad(l, k, k + 16, l + 16);
                    }
                }
            }
        }
        for side in [0, 1] {
            let ring = start + side * 128;
            let tip = self.v.len() as u32;
            self.push(
                center + Vec3::Y * ((side as f32 * 2. - 1.) * radii.y * 1.03),
                rock,
                ROCK,
                0.94,
            );
            for k in 0..16 {
                let a = ring + k;
                let b = ring + (k + 1) % 16;
                if side == 1 {
                    self.face(a, b, tip)
                } else {
                    self.face(b, a, tip)
                }
            }
        }
        self.finish(start);
    }
}
