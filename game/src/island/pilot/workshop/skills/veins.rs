//! Deep reefs carry isolated rosettes of tide glass. Rendering and pickup
//! query the same cell, normal and depletion record, independent of camera LOD.
use super::*;
use glam::{vec3, Mat3};

const PITCH: f32 = 8.4;
const REACH: f32 = 2.85;
const VIEW: f32 = 21.;
pub(super) const REGROW: f32 = 540.;
const LAYER: u64 = 0x5449444550524953;

#[derive(Clone, Copy)]
struct Vein {
    cell: [i32; 2],
    at: Vec3,
    up: Vec3,
    salt: u64,
    units: u32,
}

fn yield_at(depth: f32, chance: u64) -> u32 {
    let (cut, n) = if depth >= 65. {
        (54, 3)
    } else if depth >= 48. {
        (38, 2)
    } else if depth >= 24. {
        (23, 1)
    } else {
        return 0;
    };
    if chance % 100 < cut {
        n
    } else {
        0
    }
}
fn position(seed: u64, [i, j]: [i32; 2]) -> (f32, f32, u64) {
    let salt = world::key(seed, LAYER, i, j, 0);
    let offset = |bits: u64| 0.15 + (bits & 1023) as f32 * (0.70 / 1023.);
    (
        (i as f32 + offset(salt >> 12)) * PITCH,
        (j as f32 + offset(salt >> 24)) * PITCH,
        salt,
    )
}

impl Vein {
    fn locate(seed: u64, cell: [i32; 2]) -> Option<Self> {
        let (x, z, salt) = position(seed, cell);
        if salt % 100 >= 54 || x.abs().max(z.abs()) > world::bound() - 1. {
            return None;
        }
        let (at, n) = terrain::bed_contact(x, z);
        let units = yield_at(-at.y, salt);
        if units == 0 || n.y < 0.63 || !at.is_finite() {
            return None;
        }
        let up = n.lerp(Vec3::Y, 0.24).normalize_or(Vec3::Y);
        // Reject occluded and buried clusters, including player-built floors.
        let eye = at + up * 0.65;
        if !terrain::safe(eye) || !clearance::swimmable(eye, 0.24) || !construction::swimmable(eye)
        {
            return None;
        }
        Some(Self {
            cell,
            at,
            up,
            salt,
            units,
        })
    }
    fn tip(self) -> Vec3 {
        self.at + self.up * 0.43
    }
    fn draw(self, m: &mut Mesh, t: f32, near: bool) {
        let phase = (self.salt >> 36) as f32 * 0.000_001;
        let up = self.up;
        let a = up.any_orthonormal_vector();
        let b = up.cross(a);
        let span = 0.91 + 0.16 * self.units as f32;
        let warm = self.units > 1;
        let root = if warm {
            vec3(0.34, 0.15, 0.49)
        } else {
            vec3(0.042, 0.21, 0.32)
        };
        let sky = if warm {
            vec3(1.43, 0.57, 1.66)
        } else {
            vec3(0.19, 1.30, 1.57)
        };
        let flash = vec3(1.46, 1.86, 1.62) * (0.91 + 0.12 * (t * 1.85 + phase).sin());
        let count = if near { 5 + self.units * 2 } else { 4 };
        let rotation = Mat3::from_cols(a, up, -b);
        garrison::mineral(
            m,
            self.at - up * 0.035,
            rotation,
            vec3(0.34, 0.18, 0.29) * span,
            root * 0.72,
            20.25,
        );
        for i in 0..count {
            let theta = phase + (i as f32) * 2.39996;
            let radial = a * theta.cos() + b * theta.sin();
            let center = i == 0;
            let rise = if center {
                0.67
            } else {
                0.25 + 0.24 * (theta * 7.).cos().abs()
            };
            let radius = if center {
                0.112
            } else {
                0.052 + 0.024 * (theta * 5.).sin().abs()
            };
            let tilt = if center {
                0.03
            } else {
                0.24 + i as f32 * 0.075
            };
            let axis = (up + radial * tilt).normalize();
            let x = axis.any_orthonormal_vector();
            let z = axis.cross(x);
            let base = self.at + up * 0.045 + radial * (if center { 0. } else { 0.17 * span });
            let vertex = |j: u32, u: f32, r: f32| {
                let q = theta + j as f32 * std::f32::consts::FRAC_PI_3;
                base + (axis * (rise * u) + (x * q.cos() + z * q.sin()) * (radius * r)) * span
            };
            let tip = base + axis * rise * span;
            for j in 0..6 {
                let shade = 0.63 + 0.37 * (theta + j as f32 * 4.).cos().abs();
                let lower = [vertex(j, -0.13, 0.62), vertex(j + 1, -0.13, 0.62)];
                let lip = [vertex(j, 0.73, 1.), vertex(j + 1, 0.73, 1.)];
                let normal = (lower[1] - lower[0]).cross(lip[1] - lower[0]).normalize();
                let idx = m.v(lower[0], normal, root, 20.25, 1.);
                m.v(lower[1], normal, root, 20.25, 1.);
                m.v(lip[1], normal, sky * shade, 20.25, 1.);
                m.v(lip[0], normal, sky * shade, 20.25, 1.);
                m.quad(idx, idx + 1, idx + 2, idx + 3);
                let n = (lip[1] - lip[0]).cross(tip - lip[0]).normalize();
                let idx = m.v(lip[0], n, sky * shade, 110., 1.);
                m.v(lip[1], n, sky * shade, 110., 1.);
                m.v(tip, n, flash, 110., 1.);
                m.tri(idx, idx + 1, idx + 2);
            }
        }
    }
}

impl Skills {
    fn local_veins(&self, c: Camera, radius: f32, mut visit: impl FnMut(Vein)) {
        if c.eye.y > -23. + radius {
            return;
        }
        let seed = world::active().seed;
        let cell = |v: f32| (v / PITCH).floor() as i32;
        for i in cell(c.eye.x - radius)..=cell(c.eye.x + radius) {
            for j in cell(c.eye.z - radius)..=cell(c.eye.z + radius) {
                let id = [i, j];
                if self.drying.contains_key(&id) {
                    continue;
                }
                if let Some(vein) = Vein::locate(seed, id) {
                    if vein.tip().distance_squared(c.eye) < radius * radius {
                        visit(vein)
                    }
                }
            }
        }
    }
    pub fn draw(&self, m: &mut Mesh, c: Camera) {
        self.local_veins(c, VIEW, |v| {
            v.draw(m, c.t, v.at.distance_squared(c.eye) < 11. * 11.)
        });
    }
    fn focus(&self, c: Camera) -> Option<Vein> {
        if c.motion.foot || c.float {
            return None;
        }
        let mut best = None;
        let mut score = 0.;
        self.local_veins(c, REACH, |v| {
            let ray = v.tip() - c.eye;
            let alignment = ray.normalize_or_zero().dot(c.dir());
            let weight = alignment - ray.length() * 0.09;
            if alignment > 0.63 && weight > score && foragers::visible(c.eye, v.tip()) {
                best = Some(v);
                score = weight;
            }
        });
        best
    }
    pub fn gather_hint(&self, c: Camera) -> Option<String> {
        let v = self.focus(c)?;
        if self.air <= 0. {
            return Some("Surface for air before gathering".into());
        }
        Some(format!("Harvest tide prism   x{}", v.units))
    }
    fn collect(&mut self, v: Vein) -> Option<String> {
        if self.drying.contains_key(&v.cell) {
            return None;
        }
        if self.air <= 0. {
            return Some("Rise for air before gathering".into());
        }
        self.drying.insert(v.cell, REGROW);
        self.prisms = self.prisms.saturating_add(v.units);
        self.practice(DIVE, 2., false);
        Some(format!(
            "Tide prism  +{}     /     {} in pack",
            v.units, self.prisms
        ))
    }
    pub fn gather(&mut self, c: Camera) -> Option<String> {
        self.collect(self.focus(c)?)
    }

    // A test camera is selected from the same live generator as the player.
    // It may only visit a prism that the real interaction ray can reach.
    #[allow(dead_code)]
    pub fn prism_site(&self, c: Camera) -> Option<Camera> {
        let seed = world::active().seed;
        for radius in 1_i32..=48 {
            for j in -radius..radius {
                for id in [[radius, j], [-j, radius], [-radius, -j], [j, -radius]] {
                    let Some(v) = Vein::locate(seed, id) else {
                        continue;
                    };
                    let eye = v.tip() + v.up * 1.02 + vec3(0.82, 0.18, 1.14);
                    if !terrain::safe(eye) || !clearance::swimmable(eye, 0.3) {
                        continue;
                    }
                    let mut cam = super::super::aim_from(c, eye, v.tip());
                    cam.motion.foot = false;
                    if self.focus(cam).is_some_and(|hit| hit.cell == v.cell) {
                        return Some(cam);
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vein {
        Vein {
            cell: [-7, 2],
            at: vec3(-60., -53., 19.),
            up: Vec3::Y,
            salt: 7,
            units: 2,
        }
    }
    #[test]
    fn fields_follow_depth_across_different_seeds() {
        let mut positions = Vec::new();
        for seed in [693417u64, 405, 408] {
            let mut yields = [0; 4];
            for x in -22..22 {
                for z in -22..22 {
                    let key = [x, z];
                    let p = position(seed, key);
                    assert_eq!(p, position(seed, key));
                    assert_eq!((p.0 / PITCH).floor() as i32, x);
                    assert_eq!((p.1 / PITCH).floor() as i32, z);
                    for (i, depth) in [23.99, 24., 48., 65.].iter().enumerate() {
                        yields[i] += yield_at(*depth, p.2);
                    }
                }
            }
            assert_eq!(yields[0], 0);
            assert!(yields[1] > 0 && yields[1] < yields[2] && yields[2] < yields[3]);
            let origin = position(seed, [1, 1]);
            assert!(!positions.contains(&origin));
            positions.push(origin);
        }
    }
    #[test]
    fn no_duplicate_collection_or_reload_refresh() {
        let mut s = Skills::default();
        let v = sample();
        s.air = 0.;
        assert!(s.collect(v).unwrap().contains("air"));
        assert_eq!(s.prisms, 0);
        s.breathe(0., 3., false);
        assert!(s.collect(v).is_some());
        s.clock(30.);
        let mut restored = Skills::load(&s.save());
        assert_eq!(restored.prisms, 2);
        assert_eq!(restored.air, s.air);
        assert!(restored.collect(v).is_none());
        restored.clock(REGROW - 30.);
        assert!(restored.collect(v).is_some());
        assert_eq!(restored.prisms, 4);
    }
    #[test]
    fn crystal_facets_have_valid_normals_at_both_distances() {
        let mut counts = [0; 2];
        for (i, near) in [false, true].into_iter().enumerate() {
            let mut m = Mesh::default();
            sample().draw(&mut m, 11., near);
            counts[i] = m.idx.len();
            for v in &m.vtx {
                assert!(Vec3::from_array(v.p).is_finite());
                assert!(Vec3::from_array(v.n).is_normalized());
            }
            assert!(m.idx.iter().all(|&n| (n as usize) < m.vtx.len()));
        }
        assert!(counts[0] > 0 && counts[1] > counts[0]);
    }
}
