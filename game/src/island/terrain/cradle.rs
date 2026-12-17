//! One continuous, closed surface. The collision bins, dive camera, shore
//! survey and streamed triangles all use the same cut under the north rim.
use super::*;
impl Field {
    pub(super) fn cradle_vault(&mut self) {
        let base = self.v.len() as u32;
        let (rows, cols) = (72, 64);
        for k in 0..=rows {
            let t = k as f32 / rows as f32;
            let z = -17.8 + 12.6 * t;
            let bell = ramp(3.4, 1.45, (z + 10.25).abs());
            let lip = ramp(0., 0.11, t) * ramp(1., 0.85, t);
            let mid = 0.55 + bell * 2.47;
            let top = 3.05 + bell * 0.85 + (1.51 * z).cos() * 0.23;
            let low = -1.55 + 4.48 * bell + 0.12 * (2.5 * z).sin();
            let taper = 0.07 + 0.93 * lip.sqrt();
            for j in 0..cols {
                let (s, c) = (TAU * j as f32 / cols as f32).sin_cos();
                let w = taper / (c.powi(4) + s.powi(4)).sqrt().sqrt();
                let x = c * w * (4.35 + 0.36 * (z * 1.14).cos());
                let arch = (x * 0.25).powi(2) * 0.8;
                let y = mid
                    + s * w
                        * (if s > 0. {
                            top - mid - arch
                        } else {
                            mid - low + arch
                        });
                let p = lagoon::CENTRE + vec3(x, y, z);
                let ledge = 0.21 * (5.1 * y + 0.7 * z).sin()
                    + 0.24 * strata(p.x + p.y, p.z, 1.6, self.geo.noise_seed(207));
                let p = p + vec3(c, s, 0.) * (ledge * taper);
                let color = stone(p).lerp(vec3(0.23, 0.42, 0.15), ramp(0.14, 0.86, s) * 0.78);
                self.push(p, color, ROCK, 0.53 + 0.41 * ramp(-0.7, 0.8, s));
            }
        }
        for i in 0..rows {
            for j in 0..cols {
                let a = base + i * cols + j;
                let b = base + i * cols + (j + 1) % cols;
                self.quad(a, b, b + cols, a + cols);
            }
        }
        for i in [0, rows] {
            let a = base + i * cols;
            for j in 1..cols - 1 {
                if i == 0 {
                    self.face(a, a + j + 1, a + j);
                } else {
                    self.face(a, a + j, a + j + 1);
                }
            }
        }
        self.finish(base);
    }
}
