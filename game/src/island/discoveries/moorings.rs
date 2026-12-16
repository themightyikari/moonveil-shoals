//! A short, broken mooring run connects local kelp landmarks.
//! Placement depends on the world, never on the direction of arrival.
use super::*;
use crate::util::Rng;
use std::cell::RefCell;

#[derive(Clone, Copy)]
struct Way {
    a: Vec3,
    b: Vec3,
    d: Vec3,
    side: Vec3,
    seed: u64,
    main: bool,
}
impl Way {
    fn new(a: Vec3, b: Vec3, seed: u64, main: bool) -> Self {
        let d = (b - a).with_y(0.);
        let side = d.normalize_or_zero().cross(Vec3::Y);
        Self {
            a,
            b,
            d,
            side,
            seed,
            main,
        }
    }
    fn at(&self, t: f32) -> Vec3 {
        let bend = (hash(self.seed, 11) * 2. - 1.) * self.d.length().min(32.) * 0.17;
        self.a.lerp(self.b, t) + self.side * (bend * (t * std::f32::consts::PI).sin())
    }
    fn distance(&self, p: Vec3) -> f32 {
        let t = ((p - self.a).dot(self.d) / self.d.length_squared().max(0.01)).clamp(0., 1.);
        (p - self.at(t)).with_y(0.).length_squared()
    }
}
thread_local! {
    static WAYS: RefCell<Option<(world::Spec,Vec<Way>)>>=const{RefCell::new(None)};
}
fn paths<T>(f: impl FnOnce(&[Way]) -> T) -> T {
    let spec = world::active();
    WAYS.with(|cache| {
        if !cache.borrow().as_ref().is_some_and(|(s, _)| *s == spec) {
            let mut out = Vec::new();
            if spec.generator >= 5 {
                let chart = all();
                let bell = chart.iter().find(|s| s.key == 9);
                if let Some(ship) = chart.iter().find(|s| s.key == 2) {
                    let a = bell.filter(|b| b.p.distance(ship.p) < 66.).map_or_else(
                        || ship.p + (ship.eye - ship.p).with_y(0.).normalize_or_zero() * 30.,
                        |s| s.p,
                    );
                    out.push(Way::new(a, ship.p, spec.seed, true));
                }
                for s in layout().sites.iter().filter(|s| s.key == 7) {
                    let seed = world::key(
                        spec.seed,
                        0x6b656c70736561,
                        s.p.x.floor() as i32,
                        s.p.z.floor() as i32,
                        0,
                    );
                    let face = (s.eye - s.p).with_y(0.).normalize_or_zero();
                    let a = s.p
                        + face * (22. + hash(seed, 0) * 16.)
                        + face.cross(Vec3::Y) * (hash(seed, 16) - 0.5) * 12.;
                    out.push(Way::new(a, s.p, seed, false))
                }
            }
            *cache.borrow_mut() = Some((spec, out));
        }
        f(&cache.borrow().as_ref().unwrap().1)
    })
}

pub(in crate::island) fn forest_path(p: Vec3) -> f32 {
    paths(|ways| {
        ways.iter()
            .filter(|w| (w.b.x - p.x).abs() < 78. && (w.b.z - p.z).abs() < 78.)
            .map(|w| w.distance(p))
            .fold(1600., f32::min)
            .sqrt()
    })
}

// Small reminders of the wreck sit at the verge. Fit against the actual
// streamed meshes and existing swim envelopes before creating any geometry.
pub(in crate::island) fn salvage(
    m: &mut Mesh,
    occupied: &mut clearance::Tile,
    orbits: &[clearance::Orbit],
    i: i32,
    j: i32,
) {
    let center = vec3((i * 64 + 32) as f32, 0., (j * 64 + 32) as f32);
    paths(|ways| {
        for w in ways {
            if (w.b - center).with_y(0.).length_squared() > 119. * 119. {
                continue;
            }
            let mut rng = Rng::new(w.seed ^ 0x565f526f7065);
            let marked = w.main || rng.chance(0.47);
            let count = if w.main {
                3
            } else if marked {
                2
            } else {
                1
            };
            for n in 0..count {
                let salt = world::key(w.seed, 0x441c, 0, 0, n);
                let mut g = Rng::new(salt);
                let lamp = marked && n == 0;
                let t = if w.main {
                    [0.31, 0.51, 0.66][n as usize]
                } else if n == 0 {
                    g.range(0.25, 0.44)
                } else {
                    0.55
                };
                let side = if g.chance(0.5) { 1. } else { -1. };
                let scale = g.range(0.76, 1.16);
                let wish = w.at(t) + w.side * side * g.range(2.3, 4.1);
                let tile = |p: Vec3| ((p.x / 64.).floor() as i32, (p.z / 64.).floor() as i32);
                if tile(wish) != (i, j) {
                    continue;
                }
                let attempts = if lamp && w.main { 260 } else { 90 };
                for k in 0..attempts {
                    let scale = if k >= 90 { scale * 0.84 } else { scale };
                    let q = if k == 0 {
                        wish
                    } else if k >= 90 {
                        let sign = if k % 2 == 0 { -1. } else { 1. };
                        w.at(t + g.sym() * 0.145) + w.side * sign * g.range(1.7, 4.85)
                    } else {
                        let radius = if k < 30 { 1.45 } else { 3.8 };
                        wish + w.side * g.sym() * radius + w.d.normalize_or_zero() * g.sym() * 2.7
                    };
                    if (q - center).with_y(0.).abs().max_element() > 30.65
                        || w.distance(q) < 1.55 * 1.55
                    {
                        continue;
                    }
                    let (p, up) = terrain::bed_contact(q.x, q.z);
                    let y = if lamp { 1.65 } else { 0.70 };
                    if up.y < 0.92
                        || p.y > -1. - y * scale
                        || habitat::column(p.x, p.z).dominant() != 2
                    {
                        continue;
                    }
                    let mut blocked = false;
                    for level in 0..if lamp { 4 } else { 2 } {
                        let r = if lamp { 0.55 } else { 0.71 } * scale;
                        let c = p + Vec3::Y * scale * (0.18 + 0.388 * level as f32);
                        if !occupied.clear(c, r)
                            || !clearance::resident_clear(c, r)
                            || clearance::reserved(c, r)
                            || orbits.iter().any(|a| a.overlaps(c, r))
                            || crate::island::discoveries::reserved(c, r)
                        {
                            blocked = true;
                            break;
                        }
                    }
                    if blocked {
                        continue;
                    }
                    let along = w.d.normalize_or_zero();
                    let start = m.blocks.len();
                    instruments::lost_gear(m, p, along, scale, lamp, salt);
                    occupied.add_blocks(&m.blocks[start..]);
                    if std::env::var_os("MOONVEIL_BENTHOS").is_some() {
                        eprintln!("Kelp salvage {lamp} {p:?}");
                    }
                    break;
                }
            }
        }
    })
}

#[test]
fn curve_has_predictable_clear_bank_and_no_height_bias() {
    let w = Way::new(vec3(-128., -9., -63.), vec3(-92., -8., -68.), 13, true);
    for k in 0..=16 {
        let p = w.at(k as f32 / 16.);
        assert!(w.distance(p + Vec3::Y * 8.) < 0.00001);
        assert!((w.distance(p + w.side * 4.) - 16.).abs() < 0.002);
    }
}
