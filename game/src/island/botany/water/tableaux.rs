//! Small arrangements in the streamed reef. The low edge faces a channel,
//! the crown sits on one shoulder, and one accent breaks the opposite bank.
//! All dimensions are in metres. Compose in world space before cutting tiles.
use super::*;
use crate::island::{discoveries, hollows, ruins};
use Form::*;

const BANK: u64 = 0x73686f616c627579;
#[derive(Clone, Copy)]
struct Stage {
    key: u64,
    center: Vec3,
    across: Vec3,
    into: Vec3,
    size: f32,
    bed: usize,
    layout: usize,
    landmark: bool,
}
impl Stage {
    fn world(&self, x: f32, z: f32) -> Vec3 {
        self.center + (self.across * x + self.into * z) * self.size
    }
    fn masks(&self, a: &Patch) -> bool {
        // A curved sand tongue lets the visitor see and swim between flanks.
        if a.p.y > -0.7 || a.bed == 2 && a.form == Kelp && !self.landmark {
            return false;
        }
        let d = (a.p - self.center) / self.size;
        let z = d.dot(self.into);
        let x = d.dot(self.across);
        if z.abs() > 8.1 || x.abs() > 9.2 {
            return false;
        }
        let channel = x - 0.87 * (z * 0.65 + self.layout as f32).sin();
        let gap = if self.landmark { 2.1 } else { 1.36 };
        let lane = channel.abs() < gap + a.r * 0.77 && z < 4.1 && z > -7.;
        let side = (x / 7.3).powi(2) + ((z - 0.54) / 5.7).powi(2) < 1.;
        (lane && (a.h > 0.47 || a.seed % 4 != 0)) || (side && a.h > 0.94)
    }
}
// A collar, a pair of receding wings, or a cascade on a diagonal bench.
// x, distance inward, crown height and radius. Numbers refer to relative
// silhouettes. Each substrate has its own assortment of growth forms.
type Slot = (f32, f32, f32, f32);
const PLANS: [[Slot; 9]; 3] = [
    [
        (-4.3, 2.4, 4.9, 1.6),
        (-5.7, -0.8, 2.7, 1.23),
        (-2.8, -0.5, 2.15, 1.01),
        (-4.4, -3., 0.9, 0.71),
        (-2.1, 4.9, 1.4, 0.86),
        (4.9, -0.1, 3.15, 1.36),
        (3.1, -2.6, 1.23, 0.76),
        (5.8, -3.2, 0.86, 0.66),
        (3.5, 3., 1.7, 0.94),
    ],
    [
        (-4.5, -1., 3.54, 1.46),
        (-6., 1.82, 2.31, 1.01),
        (-3., 1.4, 1.24, 0.75),
        (-3.8, -3.95, 1.22, 0.94),
        (-5.96, -3.1, 0.73, 0.56),
        (4.2, 3., 5.9, 1.62),
        (5.83, 0.09, 3.23, 1.14),
        (3.1, -0.48, 1.5, 0.85),
        (4.55, -2.95, 0.68, 0.55),
    ],
    [
        (-4.9, 3.8, 6.1, 1.78),
        (-2., 4.2, 3.6, 1.24),
        (-4.8, 0.59, 2.13, 1.16),
        (-6.41, -1.4, 0.91, 0.71),
        (-3.3, -1.96, 1.25, 0.78),
        (4.75, -2.43, 2.32, 1.21),
        (5.56, 0.18, 1.84, 0.93),
        (3., -4.11, 0.85, 0.61),
        (3.11, 1.24, 0.91, 0.63),
    ],
];
fn growth(bed: usize, n: usize) -> Form {
    // The first and sixth stems carry the silhouette. The nearer side
    // receives recruits in a second colour and a different growth habit.
    [
        [
            Crown, Table, Bough, Flute, Table, Bough, Flute, Meadow, Table,
        ],
        [
            Garden, Bough, Table, Garden, Meadow, Garden, Flute, Meadow, Bough,
        ],
        [Kelp, Kelp, Flute, Meadow, Kelp, Kelp, Bough, Meadow, Kelp],
        [
            Smoker, Smoker, Flute, Meadow, Bough, Bough, Flute, Meadow, Smoker,
        ],
        [
            Table, Table, Bough, Flute, Table, Bough, Table, Meadow, Flute,
        ],
        [
            Flute, Crown, Flute, Bough, Flute, Crown, Flute, Meadow, Bough,
        ],
        [
            Bough, Flute, Table, Meadow, Bough, Flute, Table, Meadow, Bough,
        ],
    ][bed][n]
}
fn stages(seed: u64, i: i32, j: i32) -> Vec<Stage> {
    let mut out = Vec::new();
    let origin = vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.);
    let sites = discoveries::all();
    let local = |v: Vec3| (v - origin).with_y(0.).abs().max_element() < 60.;
    // Frame views from the approach to the actual object. Its hull,
    // relic clearance and navigation ray are still tested for every root.
    for s in sites.iter() {
        let into = (s.target - s.eye).with_y(0.).normalize_or_zero();
        let center = s.eye + into * if s.key < 7 { 3.62 } else { 2.88 };
        if !local(center) {
            continue;
        }
        let key = world::key(seed, BANK, s.key as i32, 0, 7);
        let bed = s.key % 7;
        let across = into.cross(Y) * if key & 1 == 0 { 1. } else { -1. };
        out.push(Stage {
            key,
            center,
            into,
            across,
            size: 1.,
            bed,
            layout: (key % 3) as usize,
            landmark: true,
        });
    }
    for z in ((origin.z - 60.) / 37.).floor() as i32..=((origin.z + 60.) / 37.).floor() as i32 {
        for x in ((origin.x - 60.) / 37.).floor() as i32..=((origin.x + 60.) / 37.).floor() as i32 {
            let key = world::key(seed, BANK, x, z, 0);
            let mut g = Rng::new(key);
            if !g.chance(0.67) {
                continue;
            }
            let a = vec3(
                (x as f32 + 0.5) * 37. + g.sym() * 8.9,
                0.,
                (z as f32 + 0.5) * 37. + g.sym() * 8.9,
            );
            if !local(a) || a.abs().max_element() > 1013. {
                continue;
            }
            let (center, n) = terrain::bed_contact(a.x, a.z);
            if center.y > -3.1
                || n.y < 0.7
                || atoll::reserved(seed, center)
                || sites
                    .iter()
                    .any(|s| (s.eye - center).with_y(0.).length_squared() < 22. * 22.)
            {
                continue;
            }
            let bed = habitat::column(a.x, a.z).dominant();
            let fall = n.with_y(0.);
            let into = if fall.length() > 0.12 {
                (-fall.normalize() + ray(g.f32() * TAU) * 0.42).normalize()
            } else {
                ray(g.f32() * TAU)
            };
            let across = into.cross(Y) * if g.chance(0.5) { 1. } else { -1. };
            out.push(Stage {
                key,
                center,
                into,
                across,
                size: g.range(0.78, 1.18),
                bed,
                layout: g.below(3),
                landmark: false,
            });
        }
    }
    out
}
fn cast(s: Stage, seed: u64, nursery: &[Nursery]) -> Vec<Patch> {
    let mut out: Vec<Patch> = Vec::with_capacity(9);
    let mut g = Rng::new(s.key);
    let tone = g.below(3);
    let tall = g.range(0.8, 1.29);
    for (slot, &(x, z, h, r)) in PLANS[s.layout].iter().enumerate() {
        let key = world::mix(s.key ^ (slot as u64 * 0x5abc9f + 78));
        let mut g = Rng::new(key);
        if slot % 5 != 0 && !g.chance(0.88) {
            continue;
        }
        let a = if s.landmark {
            // Push one bank behind the subject and pull the other into
            // the foreground in the approach view. Preserve the centre.
            let dx = (x.abs() * 0.68 + 0.35 + 0.3 * g.sym()).max(2.33);
            s.world(x.signum() * dx, z * 0.58 + g.sym() * 0.38)
        } else {
            s.world(x + 0.34 * g.sym(), z + 0.42 * g.sym())
        };
        if a.abs().max_element() > 1022. {
            continue;
        }
        let (p, n) = terrain::bed_contact(a.x, a.z);
        if p.y > -1.85 || n.y < 0.64 || atoll::reserved(seed, p) || hollows::gap(p) < 1.6 {
            continue;
        }
        let sample = habitat::column(p.x, p.z);
        let bed = s.bed;
        if sample.weights[bed] < 0.21 {
            continue;
        }
        if sample.weights[6] > 0.08 {
            let t = ruins::sample(seed, p);
            if t.street > 0.25 || t.court > 0.28 || t.monument > 0.25 {
                continue;
            }
        }
        let mut grove = ecology::grove(seed, p, n, &sample);
        grove.tone = if slot < 5 { tone } else { (tone + 1) % 3 };
        grove.flow = s.into.z.atan2(s.into.x) + 0.14 * g.sym();
        let mut form = growth(bed, slot);
        if s.landmark && matches!(slot, 1 | 2 | 6 | 8) {
            form = match bed {
                2 if slot % 2 == 0 => Kelp,
                3 if slot % 2 == 1 => Smoker,
                0 | 4 | 5 => Table,
                1 => Garden,
                _ => Bough,
            };
        }
        let mut h = (h * s.size * tall * g.range(0.83, 1.2)).min(-p.y - 1.);
        if form == Kelp {
            h = (h * 2.4).min(-p.y - 1.).min(14.5)
        }
        if form == Meadow {
            h = h.min(0.68)
        }
        let mut r = (s.size * r * g.range(0.86, 1.05)).min(h * 1.14);
        if form == Smoker {
            r = r.min(h * 0.34)
        }
        if form == Kelp && discoveries::forest_path(p) < 2.8 + 1.6 * r {
            continue;
        }
        let mut b = Patch {
            colony: Some(grove),
            seed: key,
            bed,
            p,
            slope: -n.with_y(0.) / n.y,
            form,
            h,
            r,
            spread: r * if form == Kelp { 1.54 } else { 1.23 },
        };
        // Preserve a complete, testable footprint for both mesh levels and
        // for wildlife avoidance. A neighbour may retain only a small fan.
        for _ in 0..3 {
            if b.h < 0.35 || b.r < 0.22 {
                break;
            }
            if !nursery.iter().any(|v| b.near_orbit(v.center, v.r, v.guard))
                && !clearance::reserved(b.center(), b.envelope())
                && !(if s.landmark {
                    // Low precursors can skirt the hull along its real beam.
                    // Keep the approach ray clear by a full metre on both sides.
                    discoveries::bed_reserved(b.center(), b.envelope() + 0.48)
                } else {
                    discoveries::reserved(b.center(), b.envelope())
                })
                && clearance::resident_clear(b.center(), b.envelope())
                && !out
                    .iter()
                    .any(|o| (o.p - b.p).with_y(0.).length() < 0.92 * (o.r + b.r))
            {
                out.push(b);
                break;
            }
            b.h *= 0.72;
            b.r *= 0.78;
            b.spread *= 0.78;
        }
    }
    out
}
pub(super) fn arrange(seed: u64, i: i32, j: i32, nursery: &[Nursery], field: &mut Vec<Patch>) {
    let mut groups = Vec::new();
    let edge = vec3(i as f32 * 64. + 32., 0., j as f32 * 64. + 32.);
    // Use the same school set on both sides of a streaming seam.
    let mut neighbours = std::collections::BTreeMap::new();
    for s in stages(seed, i, j) {
        let x = (s.center.x / 64.).floor() as i32;
        let z = (s.center.z / 64.).floor() as i32;
        let routes = if (x, z) == (i, j) {
            nursery
        } else {
            neighbours
                .entry((x, z))
                .or_insert_with(|| reef_schools(seed, x, z))
                .as_slice()
        };
        let cast = cast(s, seed, routes);
        if cast.len() < if s.landmark { 2 } else { 4 } || !cast.iter().any(|a| a.h > 1.55) {
            continue;
        }
        if std::env::var_os("SHOALS_REEF_AUDIT").is_some()
            && (s.center - edge).with_y(0.).abs().max_element() < 32.
        {
            eprintln!(
                "Reef group {} {:?} landmark={} stems={} layout={}",
                s.bed,
                s.center,
                s.landmark,
                cast.len(),
                s.layout
            );
        }
        groups.push((s, cast));
    }
    field.retain(|a| {
        !groups.iter().any(|(s, cast)| {
            s.masks(a)
                || cast
                    .iter()
                    .any(|b| (a.p - b.p).with_y(0.).length_squared() < (a.r + b.r + 0.12).powi(2))
        })
    });
    field.extend(
        groups
            .into_iter()
            .flat_map(|(_, cast)| cast)
            .filter(|a| (a.p - edge).with_y(0.).abs().max_element() < 48.),
    );
}
#[test]
fn groups_keep_a_swim_lane() {
    for motif in PLANS {
        for (x, _, _, r) in motif {
            assert!(x.abs() - r > 0.7)
        }
    }
    for bed in 0..7 {
        assert!(growth(bed, 0) != Form::Meadow)
    }
}
