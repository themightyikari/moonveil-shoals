//! Volcanic shelves follow drowned fractures on the parent bed. Sampling is
//! independent of tile ownership, generation order and the camera trajectory.
use super::{lagoon, pacific, ruins, terrain, world, Mesh};
use crate::util::{lerp, smoothstep as ramp, vnoise2, Rng, TAU};
use glam::{vec3, Vec3};

const RIFT: u64 = 0x6661_756c_742d_3132;
const REACH: f32 = 79.;
const CLIP: f32 = 47.;
const SEARCH: f32 = REACH + CLIP;
#[derive(Clone, Copy, Debug)]
pub(super) struct Field {
    pub fissure: Vec3,
    pub dormant: Vec3,
    pub chimney: Vec3,
    pub along: Vec3,
    pub key: u64,
    bend: f32,
    turn: f32,
    width: f32,
    depth: f32,
    slope: f32,
    crown: f32,
    phase: f32,
}
#[derive(Default, Debug, Clone, Copy)]
pub(super) struct Bed {
    pub region: f32,
    pub lava: f32,
    pub dormant: f32,
    pub vents: f32,
}
impl Field {
    fn new(p: Vec3, along: Vec3, key: u64, y: f32) -> Self {
        let mut rng = Rng::new(world::mix(key ^ RIFT));
        let side = Vec3::Y.cross(along);
        let chimney = p + along * rng.range(32., 39.) + side * rng.sym() * 4.1;
        let dormant = p
            + along * rng.range(-8., 6.)
            + side * rng.range(29., 39.) * if rng.chance(0.5) { -1. } else { 1. };
        Self {
            fissure: p,
            along,
            chimney,
            dormant,
            key,
            bend: rng.range(0.84, 2.38) * if rng.chance(0.5) { -1. } else { 1. },
            turn: rng.sym(),
            width: rng.range(0.68, 1.38),
            depth: lerp(y.clamp(-44., -20.), -rng.range(20., 39.), 0.55),
            slope: rng.range(-0.19, 0.16),
            crown: rng.range(3.6, 8.5),
            phase: rng.range(0., TAU),
        }
    }
    fn side(&self) -> Vec3 {
        Vec3::Y.cross(self.along)
    }
    fn offset(&self, t: f32) -> f32 {
        self.bend * (t * 0.18).sin() + self.turn * (t * 0.37).sin() + 0.32 * (t * 0.68).sin()
    }
    pub fn channel(&self, t: f32) -> Vec3 {
        self.fissure + self.along * t + self.side() * self.offset(t)
    }
    fn noise(&self, p: Vec3, r: f32, key: u32) -> f32 {
        2. * vnoise2(p.x / r, p.z / r, (self.key as u32) ^ key) - 1.
    }
    fn gap(&self, p: Vec3) -> f32 {
        let z = (p - self.fissure).dot(self.along).clamp(-23., 24.);
        let side = self.side();
        let lane = p.distance(self.channel(z)) - 9.4;
        // The whole fan of lobes, stack aprons, and the intervening road
        // stay clear for both swimmers and unimpeded chalky mineral growth.
        let q = p - self.dormant;
        let fan = vec3(q.dot(side), 0., q.dot(self.along) * 0.93).length() - 16.35;
        let throat = p.distance(self.chimney) - 14.8;
        let way = self.dormant - self.along * 11.;
        let from = self.channel(4.);
        let path = way - from;
        let mid = from + path * ((p - from).dot(path) / path.length_squared()).clamp(0., 1.);
        fan.min(throat).min(lane).min(p.distance(mid) - 2.35)
    }
    fn sample<const H: bool>(&self, p: Vec3) -> (Bed, f32) {
        let d = p - self.fissure;
        let r2 = d.length_squared();
        if r2 > REACH * REACH {
            return (Default::default(), 0.);
        }
        let a = d.dot(self.along);
        let b = d.dot(self.side());
        let x = b - self.offset(a);
        let vents = p.distance(self.chimney);
        let fan = p - self.dormant;
        let fx = fan.dot(self.side());
        let fz = fan.dot(self.along);
        let dormant = (fx * fx + 0.86 * fz * fz).sqrt();
        let split = (x * x + (a.abs() - 24.).max(0.).powi(2)).sqrt();
        let sheet = vents.min(dormant).min(split);
        let shore = self.noise(p, 14., 4);
        let region = ramp(34., 16., sheet + 2.1 * shore);
        if region <= 0. {
            return (Default::default(), 0.);
        }
        let mut bed = Bed {
            region,
            dormant: ramp(18., 8., dormant + 1.8 * shore),
            vents: ramp(16., 7., vents + shore),
            lava: ramp(7.8, 0.8, split + 0.56 * shore),
        };
        // Extra sediment cools the levées but leaves bright fracture cores.
        bed.lava *= ramp(27., 19., a.abs());
        if !H {
            return (bed, 0.);
        }
        let rock = self.noise(p, 4.3, 13);
        let crust = self.noise(p, 1.65, 71);
        let parent = 0.77 * rock + 0.39 * crust + 1.94 * shore;
        let mid = ramp(10., 2.9, split);
        let pocket = ramp(5.1, 1.38, split + 0.31 * rock);
        // The melt runs along a water-worn floor with an almost level
        // cross-section. Only the distant flanks carry broken scoria.
        let ridge = ramp(2.66, 8.75, split) * ramp(17., 10., split);
        let radius = 2.35 * fx + 1.34 * rock + 0.43 * crust;
        let crest = (0.63 * fz + 0.5 * fx + 2.4 * shore + self.phase).cos();
        // Sheet folds trail across an older slow-moving fan. The hummocky
        // shoulders leave a low corridor along its central cooling joint.
        let ripple = 0.5 + 0.5 * (4.3 * fz + 0.12 * fx * fx + 0.27 * radius + 2.9 * rock).sin();
        let wave = ((0.51 * fz + 0.71 * fx + 2.76 * rock).sin() * 0.5 + 0.5).powi(2);
        let reach = ramp(0.9, 7.8, fx.abs() + 0.52 * rock);
        let flow = 0.52 * ripple + wave * (0.21 + 0.98 * reach) + 0.72 * rock + reach * 1.16;
        let height = self.depth
            + self.slope * a
            + (0.23 - 0.18 * pocket) * parent
            + ridge
                * self.crown
                * (0.43 + 0.16 * crest + 0.19 * rock).max(0.06)
                * ramp(12., 22., vents)
            - pocket * (0.46 + 0.34 * self.width)
            + mid * (0.31 - 0.25 * pocket) * rock
            + bed.dormant * (flow + 1.4)
            + 0.82 * bed.vents * ramp(10., 0., vents)
            + ramp(10., 21., sheet) * (parent * 2.57 + 1.94 * crest);
        (bed, height.min(-10.))
    }
}

struct Plan {
    seed: u64,
    sites: Vec<Field>,
    bins: Vec<Vec<usize>>,
}
fn cell(x: f32) -> usize {
    ((x / 64.).floor() as i32 + 16).clamp(0, 31) as usize
}
impl Plan {
    fn new(seed: u64) -> Self {
        let bed = terrain::pacific_plate(seed, 1);
        let peak = terrain::pacific_plate(seed, 2);
        let towns = ruins::districts(seed);
        let banks = pacific::banks(seed);
        let lagoons = lagoon::coves(seed);
        let mut picks = Vec::new();
        for i in 0..1570 {
            let key = world::key(seed, RIFT, 0, 0, i);
            let mut g = Rng::new(key);
            let p = vec3(g.sym() * 911., 0., g.sym() * 911.);
            if p.abs().max_element() < 355.
                || banks
                    .iter()
                    .any(|q| p.distance_squared(q.basin + q.out * 21.) < 184. * 184.)
                || lagoons
                    .iter()
                    .any(|&(q, _)| p.distance_squared(q) < 125. * 125.)
                || towns
                    .iter()
                    .any(|q| p.distance_squared(q.court) < 171. * 171.)
            {
                continue;
            }
            let y = bed(p);
            if !(-93. ..-8.).contains(&y) {
                continue;
            }
            let yaw = g.f32() * TAU;
            let mut best = f32::MIN;
            let mut candidate = None;
            // Prefer terraces bounded by changing slopes. The open sea can
            // see glowing terraces from below as well as when cresting them.
            for j in 0..6 {
                let (s, c) = (yaw + j as f32 * TAU / 6.).sin_cos();
                let d = Field::new(p, vec3(c, 0., s), key, y);
                let flank = bed(d.dormant);
                let throat = bed(d.chimney);
                let tail = bed(d.channel(-22.));
                if flank.max(throat).max(tail) > -6. {
                    continue;
                }
                let score = -0.56 * (y + 33.).abs()
                    - 0.28 * (throat + 36.).abs()
                    - 0.26 * (flank + 26.).abs()
                    - 0.13 * (tail + 32.).abs()
                    + 0.46 * (flank - throat).clamp(-12., 13.)
                    + 6. * g.sym();
                if score > best {
                    candidate = Some(d);
                    best = score;
                }
            }
            if let Some(site) = candidate {
                picks.push((site, best));
            }
        }
        picks.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut sites = Vec::<Field>::new();
        let mut bins = vec![Vec::new(); 1024];
        let wanted = 9 + (world::mix(seed ^ RIFT ^ 0xd1) % 6) as usize;
        for (d, _) in picks {
            if sites
                .iter()
                .any(|v| v.fissure.distance_squared(d.fissure) < (2. * REACH).powi(2))
            {
                continue;
            }
            // Keep even narrow surface crests, on all relief settings.
            if [
                d.dormant,
                d.chimney,
                d.fissure,
                d.channel(-23.),
                d.channel(16.),
            ]
            .iter()
            .any(|&q| {
                peak(q) > -5.
                    || (0..18).any(|k| {
                        let (s, c) = (k as f32 * TAU / 9.).sin_cos();
                        peak(q + vec3(c, 0., s) * if k < 9 { 18. } else { 9. }) > -4.3
                    })
            }) {
                continue;
            }
            let p = d.fissure;
            for j in cell(p.z - SEARCH)..=cell(p.z + SEARCH) {
                for i in cell(p.x - SEARCH)..=cell(p.x + SEARCH) {
                    bins[32 * j + i].push(sites.len())
                }
            }
            sites.push(d);
            if sites.len() == wanted {
                break;
            }
        }
        Self { seed, sites, bins }
    }
    fn near(&self, p: Vec3) -> impl Iterator<Item = &Field> {
        self.bins[32 * cell(p.z) + cell(p.x)]
            .iter()
            .map(|&i| &self.sites[i])
    }
}

fn plan<T>(seed: u64, f: impl FnOnce(&Plan) -> T) -> T {
    thread_local! {
        static PLANS:std::cell::RefCell<Vec<Plan>>=const{std::cell::RefCell::new(Vec::new())};
    }
    PLANS.with(|plans| {
        if let Some(p) = plans.borrow().iter().rev().find(|p| p.seed == seed) {
            return f(p);
        }
        let next = Plan::new(seed);
        let mut cache = plans.borrow_mut();
        if cache.len() == 2 {
            cache.remove(0);
        }
        cache.push(next);
        f(cache.last().unwrap())
    })
}
pub(super) fn fields(seed: u64) -> Vec<Field> {
    plan(seed, |p| p.sites.clone())
}
pub(super) fn gap(seed: u64, p: Vec3) -> f32 {
    let p = p.with_y(0.);
    if p.abs().max_element() < 355. - SEARCH {
        return CLIP;
    }
    plan(seed, |q| q.near(p).map(|v| v.gap(p)).fold(CLIP, f32::min))
}
fn field<const H: bool>(seed: u64, p: Vec3) -> (Bed, f32) {
    let p = p.with_y(0.);
    if p.abs().max_element() < 355. - REACH {
        return (Default::default(), 0.);
    }
    plan(seed, |q| {
        q.near(p)
            .map(|v| v.sample::<H>(p))
            .find(|(b, _)| b.region > 0.)
            .unwrap_or_default()
    })
}
pub(super) fn sample(seed: u64, p: Vec3) -> Bed {
    field::<false>(seed, p).0
}
pub(super) fn elevation(seed: u64, x: f32, z: f32, base: f32) -> f32 {
    let (bed, y) = field::<true>(seed, vec3(x, 0., z));
    lerp(base, y, bed.region * ramp(-1.15, -5.4, base))
}

#[path = "ember/stone.rs"]
mod stone;
pub(super) use stone::populate;
