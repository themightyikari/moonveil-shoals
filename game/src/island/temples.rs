//! The cliff necropolis is laid out in the same coordinates as the walking mesh.
//! Local +z faces the landing and local zero is the height of the bridge.
use super::*;
mod layout;
pub(super) use layout::Plan;
#[derive(Clone, Copy, Debug)]
pub(super) struct Site {
    pub o: Vec3,
    pub front: Vec3,
    pub salt: u64,
    pub side: f32,
    pub kind: usize,
}
impl Site {
    pub fn at(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.o + self.right() * x + Vec3::Y * y + self.front * z
    }
    pub fn right(self) -> Vec3 {
        Vec3::Y.cross(self.front)
    }
    pub fn local(self, p: Vec3) -> Vec3 {
        let v = p - self.o;
        vec3(v.dot(self.right()), v.y, v.dot(self.front))
    }
    pub fn name(self) -> &'static str {
        ["The Tide Archive", "The Split Hall", "Court of Lanterns"][self.kind]
    }
    pub fn nadir(self) -> f32 {
        [-11.5, -17., -22.][self.kind]
    }
    pub fn bridge(self, z: f32) -> f32 {
        let t = (1. - z.abs() / 6.).clamp(0., 1.);
        self.side
            * match self.kind {
                0 => 0.,
                1 => 3.3 * (t * 1.7).min(1.),
                _ => t * 2.55 * (z * 0.66).sin(),
            }
    }
    pub fn entry(self, mut c: Camera) -> Camera {
        let eye = self.at(0., walking::EYE, 15.15);
        c.look(eye, self.at(0., 2.42, 5.0));
        c.float = false;
        c.eye = eye;
        c.motion.foot = true;
        c.fov = 70.;
        c
    }
    pub fn guard(self, p: Vec3) -> bool {
        self.guard_radius(p, 0.)
    }
    pub fn guard_radius(self, p: Vec3, radius: f32) -> bool {
        let a = self.local(p);
        let width = if a.z < -9. + radius { 26.5 } else { 15.6 };
        a.z < 23. + radius
            && a.z > -50. - radius
            && a.y < 18. + radius
            && a.x.abs() < width + radius
    }
}
pub(super) fn planters() -> Vec<Vec3> {
    terrain::sites()
        .iter()
        .flat_map(|s| [-1., 1.].map(|q| s.at(4.7 * q, 1.16, 12.2)))
        .collect()
}
pub(super) fn reserved(p: Vec3) -> bool {
    terrain::in_temple(p)
}
pub(super) fn nearby(p: Vec3) -> Option<Site> {
    terrain::sites().iter().find(|s| s.guard(p)).copied()
}
// Choose an unused promontory on the seaward side of an island. Searching
// the original elevation samples protects trails, atolls and old dive sites.
pub(super) fn plans(seed: u64, generator: u32, height: impl Fn(Vec3) -> f32) -> Vec<Site> {
    if generator < 11 {
        return Vec::new();
    }
    let islands = atoll::islands_for(seed, generator);
    let mut result: Vec<Site> = Vec::new();
    for m in islands.iter() {
        let salt = world::key(seed, 0x736872696e65, m.id as i32, 0, 0);
        let mut rng = crate::util::Rng::new(salt);
        let mut best = f32::INFINITY;
        let mut choice = None;
        for _ in 0..420 {
            let theta = rng.f32() * std::f32::consts::TAU;
            let ray = vec3(theta.cos(), 0., theta.sin());
            let p = m.o + ray * rng.range(66., 121.);
            if p.abs().max_element() > 227.
                || p.x.abs() < 111. && p.z.abs() < 101.
                || p.distance(vec3(91., 0., 51.)) < 59.
                || p.distance(vec3(215., 0., 217.)) < 39.
                || result.iter().any(|s| s.o.distance(p) < 62.)
            {
                continue;
            }
            if islands.iter().any(|a| {
                let (x, z) = a.local(p);
                x.hypot(z) < 66. || z.abs() < 21. && x.abs() < 85. || x.abs() < 20. && z.abs() < 90.
            }) {
                continue;
            }
            let tilt = rng.range(-0.45, 0.45);
            let front = (-ray + Vec3::Y.cross(ray) * tilt).normalize();
            let s = Site {
                o: p.with_y(2.24),
                front,
                kind: ((world::mix(seed ^ 0xab8834) % 3 + m.id as u64) % 3) as usize,
                side: if salt & 128 == 0 { 1. } else { -1. },
                salt,
            };
            let mut score = (p.distance(m.o) - 71.).abs() * 0.34 + rng.f32() * 4.;
            // The whole projection, including the outer retaining walls,
            // must stay inside the 512 m resident walking mesh.
            if generator >= 13 && s.guard_radius(terrain::lagoon::CENTRE, 26.)
                || [-25., 25.]
                .into_iter()
                .any(|x| s.at(x, 0., -49.).abs().max_element() > 249.)
                || result
                    .iter()
                    .any(|a| s.at(0., 0., -14.).distance(a.at(0., 0., -14.)) < 83.)
            {
                continue;
            }
            let mut high = -1000f32;
            for z in [-13., -7., 0., 7., 14., 22.] {
                for x in [-11., 0., 11.] {
                    let h = height(s.at(x, 0., z));
                    high = high.max(h);
                    score += 0.07 * (h + if z > 12. { 2. } else { 8. }).abs()
                }
            }
            if high > 1. || score >= best {
                continue;
            }
            for z in [-18., -26., -34., -43., -48.] {
                for x in [-22., -11., 0., 11., 22.] {
                    let pt = s.at(x, 0., z);
                    high = high.max(height(pt));
                    if islands.iter().any(|a| a.o.distance(pt) < 54.) {
                        high = 100.;
                        break;
                    }
                }
                if high > 1. {
                    break;
                }
            }
            if high > 1.0 {
                continue;
            }
            if score < best {
                best = score;
                choice = Some(s);
            }
        }
        if let Some(site) = choice {
            result.push(site)
        }
    }
    result
}
pub(super) fn bed(s: Site, original: Vec3) -> Vec3 {
    if (original - s.o).with_y(0.).length_squared() > 62. * 62. {
        return original;
    }
    let a = s.local(original);
    let edge = (a.x.abs() - 12.).max(a.z.abs() - 13.);
    let channel = (a.x.abs() - 3.4).max((a.z - 14.).abs() - 9.);
    let annex = (a.x.abs() - 23.).max((a.z + 29.6).abs() - 18.2);
    let weight = crate::util::smoothstep(5., 0., edge.min(channel).min(annex));
    let groove = (a.x.abs() - 6.).max(a.z.abs() - 5.);
    let tide = crate::util::smoothstep(4., 0., groove);
    let level = -3.6
        + (s.nadir() + 3.6) * tide
        + 0.62 * (0.86 * a.z + 0.58 * a.x).sin()
        + 0.26 * (a.z * 1.6 - a.x * 2.7).cos();
    original.with_y(original.y + (level - original.y) * weight)
}
