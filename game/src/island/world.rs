//! Stable addresses for geography and simulation. All keys use SplitMix64's
//! finalizer and fixed-width, wrapping integer arithmetic. Never use iteration
//! order, a thread id or the platform's HashMap hasher for world identity.
use super::*;
use sha2::{Digest, Sha256};
use std::sync::RwLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spec {
    pub seed: u64,
    pub generator: u32,
    pub relief: u32,
    pub revision: u32,
}
pub const AWAKENING: Spec = Spec { generator: 15, revision: 15, ..DEFAULT };
pub const DEFAULT: Spec = Spec {generator:14,revision:14,..V13};
pub const V13: Spec = Spec {generator:13,revision:13,..V12};
pub const V12: Spec = Spec {generator:12,revision:12,..V11};
pub const V11: Spec = Spec {
    generator: 11,
    revision: 11,
    ..V10
};
pub const V10: Spec = Spec {
    generator: 10,
    revision: 10,
    ..V9
};
pub const V9: Spec = Spec {
    generator: 9,
    revision: 9,
    ..V8
};
pub const V8: Spec = Spec {
    generator: 8,
    revision: 8,
    ..V7
};
pub const V7: Spec = Spec {
    generator: 7,
    revision: 7,
    ..V6
};
pub const V6: Spec = Spec {
    generator: 6,
    revision: 6,
    ..V5
};
pub const V5: Spec = Spec {
    generator: 5,
    revision: 5,
    ..V4
};
pub const V4: Spec = Spec {
    generator: 4,
    revision: 4,
    ..V3
};
pub const V3: Spec = Spec {
    generator: 3,
    revision: 3,
    ..V2
};
pub const V2: Spec = Spec {
    seed: 2036,
    generator: 2,
    relief: 1,
    revision: 2,
};
pub const LEGACY: Spec = Spec {
    seed: 0,
    generator: 1,
    relief: 1,
    revision: 1,
};
pub const MAP_W: u32 = 384;
pub const MAP_H: u32 = 272;
pub const DEMO: u64 = 0x44454d4f;
pub const WILDLIFE: u64 = 0x46495348;
pub const WEATHER: u64 = 0x5241494e;
pub const PLACES: u64 = 0x504c41434553;
pub const THEMES: [&str; 6] = [
    "Violet garden",
    "Sunlit lagoon",
    "Kelp forest",
    "Ember shelf",
    "Pacific blue",
    "Abyssal glow",
];
pub const SHAPES: [&str; 3] = ["Low islands", "Varied", "Steep cliffs"];
pub const SEEDS: [u64; 6] = [2036, 81, 405, 1317, 507, 9597];
static CURRENT: RwLock<Spec> = RwLock::new(DEFAULT);
pub fn active() -> Spec {
    *CURRENT.read().unwrap()
}
pub fn activate(s: Spec) {
    if s != active() {
        *CURRENT.write().unwrap() = s;
        terrain::reset();
        habitat::reset();
        atlas::reset();
        clearance::reset();
    }
}
pub fn mix(mut a: u64) -> u64 {
    a = (a ^ (a >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    a = (a ^ (a >> 27)).wrapping_mul(0x94d049bb133111eb);
    a ^ (a >> 31)
}
pub fn key(seed: u64, layer: u64, x: i32, z: i32, index: u64) -> u64 {
    let tile = ((x as u32 as u64) << 32) | (z as u32 as u64);
    mix(mix(mix(seed ^ 0x243f6a8885a308d3) ^ layer)
        ^ mix(tile)
        ^ index.wrapping_mul(0x9e3779b97f4a7c15))
}
pub fn palette(s: Spec) -> usize {
    if s.generator == 1 {
        1
    } else {
        (mix(s.seed ^ 0xa0761d6478bd642f) % 6) as usize
    }
}
pub fn suggestion(name: &str) -> (usize, usize) {
    let n = name.to_ascii_lowercase();
    if n.contains("kelp") {
        (2, 3)
    } else if n.contains("ruin") {
        (0, 2)
    } else if n.contains("lagoon") {
        (1, 0)
    } else if n.contains("ember") {
        (3, 4)
    } else if n.contains("pacific") {
        (4, 7)
    } else if n.contains("abyss") {
        (5, 5)
    } else {
        (0, 0)
    }
}
pub fn roll() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NONCE: AtomicU64 = AtomicU64::new(0);
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    mix(time.as_nanos() as u64 ^ NONCE.fetch_add(4213, Ordering::Relaxed)) % 999_999_999 + 1
}
impl Spec {
    pub fn theme(self) -> &'static str {
        if self.generator == 1 {
            "Original island"
        } else {
            THEMES[palette(self)]
        }
    }
    pub fn title(self) -> String {
        if self.generator == AWAKENING.generator { format!("The Awakening {}", self.seed) } else { format!("{} {}", self.theme(), self.seed) }
    }
    pub fn id(self, place: usize) -> u64 {
        // Revision changes at the same address do not invalidate visits.
        let domain = PLACES ^ ((self.generator as u64) << 48) ^ ((self.relief as u64) << 40);
        key(self.seed, domain, 0, 0, place as u64)
    }
    pub fn period(self) -> f32 {
        if self.generator == 1 {
            104.
        } else {
            96. + (key(self.seed, WEATHER, 0, 0, 0) % 43) as f32
        }
    }
    pub fn weather_speed(self) -> f32 {
        104. / self.period()
    }
    pub fn start(self, place: usize) -> Camera {
        let mut c = Camera::new();
        c.goto(place);
        if self.generator >= 2 && place == 0 {
            c.eye.y = -2.97;
            c.pitch = -0.093;
            c.yaw = -0.244;
            c.fov = 64.;
        }
        c
    }
}
pub fn command_spec() -> Option<Spec> {
    spec_from(&std::env::args().collect::<Vec<_>>())
}
pub(super) fn spec_from(args: &[String]) -> Option<Spec> {
    let param = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
    };
    if args.iter().any(|a| a == "--pilot-coast") {
        return Some(LEGACY);
    }
    if param("--seed").is_none() {
        // Offscreen reviews create their renderer before the pilot. Pick
        // one island for both, including reviews without an explicit seed.
        if args.iter().any(|a| a=="--awakening") && args.iter().any(|a| a=="--island-review") {
            static SEED: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
            return Some(Spec {seed:*SEED.get_or_init(roll),..AWAKENING});
        }
        return args
            .iter()
            .find_map(|f| track::recorded_world(std::path::Path::new(f)));
    }
    Some(Spec {
        seed: param("--seed")?.parse().ok()?,
        relief: param("--relief")
            .and_then(|x| x.parse().ok())
            .unwrap_or(1)
            .min(2),
        ..if args.iter().any(|s| s == "--awakening") {
            AWAKENING
        } else if args.iter().any(|s| s == "--v2") {
            V2
        } else if args.iter().any(|s| s == "--v3") {
            V3
        } else if args.iter().any(|s| s == "--v4") {
            V4
        } else if args.iter().any(|s| s == "--v5") {
            V5
        } else if args.iter().any(|s| s == "--v6") {
            V6
        } else if args.iter().any(|s| s == "--v13") {
            V13
        } else if args.iter().any(|s| s == "--v12") {
            V12
        } else if args.iter().any(|s|s=="--v11"){V11
        } else if args.iter().any(|s| s == "--v10") {
            V10
        } else if args.iter().any(|s| s == "--v9") {
            V9
        } else if args.iter().any(|s| s == "--v8") {
            V8
        } else if args.iter().any(|s| s == "--v7") {
            V7
        } else {
            DEFAULT
        }
    })
}
pub fn landmarks(s: Spec) -> Vec<(u64, Camera)> {
    let mut list: Vec<_> = (0..8).map(|i| (s.id(i), s.start(i))).collect();
    if s.generator >= 3 && s == active() {
        if let Some(points) = atlas::points() {
            list.extend(
                points
                    .into_iter()
                    .enumerate()
                    .map(|(i, c)| (s.id(8 + i), c)),
            );
        }
    }
    if s.generator >= 4 && s == active() {
        list.extend(
            offshore()
                .into_iter()
                .enumerate()
                .map(|(i, c)| (s.id(15 + i), c)),
        );
    }
    list
}
pub fn bound() -> f32 {
    if active().generator >= 4 {
        999.
    } else {
        255.
    }
}
// Pick an open shoulder of a reef in each quadrant. Consult only terrain
// here since botany and the clearance pass both reserve these approaches.
pub fn outer() -> [Vec3; 4] {
    static PICKS: RwLock<Option<(Spec, [Vec3; 4])>> = RwLock::new(None);
    let s = active();
    if let Some((k, v)) = *PICKS.read().unwrap() {
        if k == s {
            return v;
        }
    }
    let sites = [(-1, -1), (1, -1), (1, 1), (-1, 1)].map(|(i, j)| {
        let h = |x, z| terrain::preview(s.seed, s.generator, s.relief, x, z);
        let mut best = f32::MAX;
        let mut eye = vec3(i as f32 * 540., -4., j as f32 * 540.);
        for n in 0..1800 {
            let bits = key(s.seed, PLACES, i, j, n);
            let x = (360. + (bits % 550) as f32) * i as f32;
            let z = (360. + ((bits >> 20) % 550) as f32) * j as f32;
            // The landing also reserves a 40 m habitat accent. Keep its
            // water color and vegetation off the civic terraces.
            if s.generator >= 5
                && (super::ruins::distance(s.seed, vec3(x, 0., z)) < 42.
                    || super::ember::gap(s.seed, vec3(x, 0., z)) < 42.
                    || super::midnight::gap(s.seed, vec3(x, 0., z)) < 42.
                    || super::nacre::gap(s.seed, vec3(x, 0., z)) < 42.)
            {
                continue;
            }
            let y = h(x, z);
            let err = (y + 11.).abs();
            if err > best {
                continue;
            }
            let score = err + (h(x, z - 7.) + 11.).abs() * 0.6 + (h(x, z - 16.) + 10.).abs() * 0.28;
            if score >= best {
                continue;
            }
            let p = vec3(x, (terrain::rock_top(x, z) + 5.1).clamp(-18., -2.8), z);
            if terrain::safe(p) && terrain::safe(p - vec3(0., 0.9, 4.)) {
                best = score;
                eye = p;
            }
        }
        eye
    });
    *PICKS.write().unwrap() = Some((s, sites));
    sites
}
pub fn offshore() -> [Camera; 4] {
    outer().map(|eye| Camera {
        eye,
        pitch: -0.225,
        yaw: 0.,
        fov: 68.,
        float: false,
        ..Camera::new()
    })
}
pub fn cell(p: Vec3) -> u32 {
    if active().generator >= 4 {
        let bin = |x: f32| ((x + 1024.) / 16.).floor().clamp(0., 127.) as u32;
        return bin(p.x) + 128 * bin(p.z) + 16384 * ((-p.y).max(0.) / 12.).floor().min(10.) as u32;
    }
    let bin = |x: f32| ((x + 256.) / 8.).floor().clamp(0., 63.) as u32;
    bin(p.x) + 64 * bin(p.z) + 4096 * ((-p.y).max(0.) / 12.).floor().min(10.) as u32
}
pub fn can_swim(c: Camera, blocks: &[(Vec3, f32)]) -> bool {
    let p = c.eye;
    if c.motion.foot {
        return active().generator >= 6 && walking::valid(c);
    }
    p.is_finite()
        && p.x.abs() <= bound()
        && p.z.abs() <= bound()
        && p.y >= -123.
        && (p.y <= c.sea() + 0.46
            || (active().generator >= 5
                && p.y <= 1.501
                && (c.float || c.motion.last >= 0. && (c.t - c.motion.last).abs() < 0.11)))
        && terrain::safe(p)
        && (!c.float || terrain::safe(vec3(p.x, -0.24, p.z)))
        && if active().generator >= 4 {
            clearance::swimmable(p, 0.17)
                && (!c.float || clearance::swimmable(vec3(p.x, -0.24, p.z), 0.17))
        } else {
            blocks
                .iter()
                .all(|&(q, r)| p.distance_squared(q) >= (r + 0.17) * (r + 0.17))
        }
}
// Search outward in 3D, including above and below a rock shelf. Leave the
// original orientation and weather intact. The fixed lagoon is the last resort.
pub fn recover(c: &mut Camera, blocks: &[(Vec3, f32)]) -> bool {
    c.bob();
    if can_swim(*c, blocks) {
        return false;
    }
    if c.motion.foot {
        c.motion = Default::default();
        c.float = false;
    }
    let origin = c.eye.clamp(
        vec3(-bound() + 1., -121., -bound() + 1.),
        vec3(bound() - 1., 0.35, bound() - 1.),
    );
    for d in [
        0.05, 0.12, 0.28, 0.5, 0.8, 1.2, 1.8, 2.6, 3.6, 5., 7., 10., 14., 19., 26., 34., 45., 60.,
        80.,
    ] {
        for j in 0..72 {
            let h = if c.float {
                0.
            } else {
                (j as f32 % 9. - 4.) / 4.
            };
            let a = j as f32 * 2.399963;
            let size = (1. - h * h).sqrt();
            let mut test = *c;
            test.eye = origin + d * vec3(a.cos() * size, h, a.sin() * size);
            test.bob();
            if can_swim(test, blocks) {
                *c = test;
                return true;
            }
        }
    }
    c.goto(0);
    true
}
pub fn fingerprint(s: Spec, blocks: &[(Vec3, f32)]) -> String {
    let mut sha = Sha256::new();
    sha.update(terrain::digest().as_bytes());
    for (id, c) in landmarks(s) {
        sha.update(id.to_le_bytes());
        for n in [c.eye.x, c.eye.y, c.eye.z, c.yaw, c.pitch, c.fov] {
            sha.update(((n * 10000.).round() as i64).to_le_bytes());
        }
        sha.update([can_swim(c, blocks) as u8]);
    }
    let mut keys: Vec<_> = blocks
        .iter()
        .map(|(p, r)| [p.x, p.y, p.z, *r].map(|v| (v * 1000.).round() as i32))
        .collect();
    keys.sort_unstable();
    for k in keys {
        for v in k {
            sha.update(v.to_le_bytes())
        }
    }
    format!("{:x}", sha.finalize())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_palettes_and_orthogonal_inputs() {
        for (i, k) in SEEDS.iter().enumerate() {
            assert_eq!(
                i,
                palette(Spec {
                    seed: *k,
                    ..DEFAULT
                })
            );
        }
        let a = key(24, WILDLIFE, -1, 5, 22);
        assert_ne!(a, key(24, WEATHER, -1, 5, 22));
        assert_ne!(a, key(24, DEMO, -1, 5, 22));
        assert_ne!(a, key(24, WILDLIFE, 5, -1, 22));
        assert_eq!(a, key(24, WILDLIFE, -1, 5, 22));
        assert_ne!(DEFAULT.id(1), DEFAULT.id(2));
        assert_ne!(LEGACY.id(1), DEFAULT.id(1));
    }
}
