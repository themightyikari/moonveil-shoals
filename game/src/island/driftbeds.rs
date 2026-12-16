//! Waterborne habitat mosaics. Survey the completed topography once per world,
//! using independent streams for placement, flora, drifting food and wildlife.
//! Each bed belongs to one fine tile. Neighbouring actors can find it before
//! they cross that tile boundary and the plants never stop at a cell edge.
use super::{
    clearance, discoveries, habitat, lagoon, pacific, shoal, terrain, world, Camera, Mesh,
};
use crate::fish::species::SpeciesId;
use crate::util::{smoothstep as ramp, Rng, TAU};
use glam::{vec3, Vec3};
use std::sync::{Arc, RwLock};

const Y: Vec3 = Vec3::Y;
const TIDE: u64 = 0x64_7269_6674_3137;
const INLET: usize = 0;
const FRONT: usize = 1;
const RAFT: usize = 2;
const REGION: [usize; 3] = [1, 4, 2];

#[derive(Clone, Copy)]
struct Bed {
    kind: usize,
    key: u64,
    // The nursery's feeding depth is independent of the strip of seabed
    // beneath it. Over the drop it can be suspended high off the bottom.
    p: Vec3,
    flow: Vec3,
    eye: Vec3,
    at: Vec3,
    phase: f32,
}

impl Bed {
    fn cross(self) -> Vec3 {
        self.flow.cross(Y)
    }
    fn axis(self, u: f32) -> Vec3 {
        let k = self.phase;
        let curl = (0.36 * u + k).sin() + 0.37 * (0.78 * u - 0.32 * k).cos();
        self.p + self.flow * u + self.cross() * (curl * [0.76, 1.42, 0.92][self.kind])
    }
}
struct Plan {
    spec: world::Spec,
    sites: Vec<Bed>,
    cells: Vec<Vec<usize>>,
}
static PLAN: RwLock<Option<Arc<Plan>>> = RwLock::new(None);
fn bin(p: Vec3) -> usize {
    let i = |x: f32| ((x / 64.).floor() as i32 + 16).clamp(0, 31) as usize;
    i(p.x) + 32 * i(p.z)
}

fn plan() -> Arc<Plan> {
    let spec = world::active();
    if let Some(p) = PLAN.read().unwrap().as_ref().filter(|p| p.spec == spec) {
        return p.clone();
    }
    let mut slot = PLAN.write().unwrap();
    if let Some(p) = slot.as_ref().filter(|p| p.spec == spec) {
        return p.clone();
    }
    let sites = survey(spec);
    let mut cells = vec![Vec::<usize>::new(); 1024];
    for (k, site) in sites.iter().enumerate() {
        for x in [-21., 0., 21.] {
            for z in [-21., 0., 21.] {
                let cell = &mut cells[bin(site.p + vec3(x, 0., z))];
                if cell.last() != Some(&k) {
                    cell.push(k);
                }
            }
        }
    }
    let p = Arc::new(Plan { spec, sites, cells });
    *slot = Some(p.clone());
    p
}

fn horiz(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
fn survey(spec: world::Spec) -> Vec<Bed> {
    if spec.generator < 5 {
        return Vec::new();
    }
    let seed = spec.seed;
    let mut g = Rng::new(world::mix(seed ^ TIDE));
    let mut rank: [Vec<(f32, Bed)>; 3] = Default::default();
    let mut consider = |point: Vec3, preference: f32| {
        let x = point.x;
        let z = point.z;
        if x.abs().max(z.abs()) > 973. {
            return;
        }
        let h = habitat::column(x, z);
        let Some(kind) = REGION.iter().position(|r| *r == h.dominant()) else {
            return;
        };
        let floor = terrain::rock_top(x, z);
        let d = -floor;
        if !([3.75, 10., 5.9][kind]..[16., 68., 34.][kind]).contains(&d) {
            return;
        }
        let key = world::key(
            seed,
            TIDE,
            (x * 32.).round() as i32,
            (z * 32.).round() as i32,
            kind as u64,
        );
        let mut roll = Rng::new(key);
        let p = point.with_y(match kind {
            INLET => floor + 1.62,
            FRONT => (floor + 5.8).max(-17.),
            _ => -3.14,
        });
        let mut flow = horiz(roll.f32() * TAU);
        let shape = match kind {
            INLET => {
                let coast = lagoon::sample(seed, p);
                flow = coast.flow;
                0.46 * coast.channel + 0.31 * ramp(14., 6., d) + 0.34 * h.shelter
            }
            FRONT => {
                let shelf = pacific::sample(seed, p);
                if shelf.out.length_squared() > 0.1 {
                    flow = shelf.out.cross(Y).normalize_or(flow)
                }
                0.42 * shelf.drop + 0.24 * shelf.tower + 0.37 * h.current + 0.28 * ramp(41., 15., d)
            }
            _ => 0.41 * ramp(30., 13., d) + 0.27 * h.light + 0.24 * h.current,
        };
        let sign = if roll.chance(0.5) { 1. } else { -1. };
        let strength = h.weights[REGION[kind]];
        let score =
            preference + shape + 0.42 * strength + 0.24 * (1. - h.slope) + roll.f32() * 0.27;
        let c = Bed {
            key,
            kind,
            p,
            flow: flow.with_y(0.).normalize_or(Vec3::X) * sign,
            eye: p,
            at: p,
            phase: roll.f32() * TAU,
        };
        rank[kind].push((score, c));
    };
    // Inlets and the seaward face of Pacific banks have priority over
    // unrelated patches with a similar depth near biome boundaries.
    for (a, b) in lagoon::coves(seed) {
        let along = (b - a).with_y(0.).normalize_or(Vec3::X);
        for _ in 0..11 {
            consider(
                a + along * g.range(-16., 7.) + along.cross(Y) * g.range(-8., 8.),
                0.25,
            );
        }
    }
    for bank in pacific::banks(seed) {
        for _ in 0..7 {
            consider(
                bank.lip + bank.out * g.range(-14., 7.) + bank.out.cross(Y) * g.range(-15., 15.),
                0.29,
            );
        }
    }
    for kind in REGION {
        let a = habitat::sites()[kind];
        consider(a, 0.);
        for _ in 0..48 {
            consider(a + horiz(g.f32() * TAU) * g.range(4., 71.), 0.);
        }
    }
    for i in -15..=15 {
        for j in -15..=15 {
            consider(
                vec3(
                    i as f32 * 63. + g.sym() * 26.,
                    0.,
                    j as f32 * 63. + g.sym() * 26.,
                ),
                0.,
            );
        }
    }
    let mut all: Vec<Bed> = Vec::new();
    for (kind, list) in rank.iter_mut().enumerate() {
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        let start = all.len();
        for (_, mut c) in list.drain(..) {
            if all
                .iter()
                .any(|s| (s.p - c.p).with_y(0.).length_squared() < 57. * 57.)
            {
                continue;
            }
            if discoveries::reserved(c.p, 5.2) {
                continue;
            }
            let mut best = f32::NEG_INFINITY;
            // Look down the current in the shallows and across it on
            // feeding passes. A mid-water film track can approach from
            // this heading even before a neighbouring tile has streamed.
            let mut along = c.flow;
            if kind == FRONT {
                along = (0.36 * c.flow + c.cross()).normalize()
            }
            for (k, a) in [0.12f32, -0.31, 0.55, 3.21, 2.75, 3.69]
                .into_iter()
                .enumerate()
            {
                let heading = along * a.cos() + along.cross(Y) * a.sin();
                let eye = (c.p - heading * [6.2, 9.4, 6.9][kind] + Y * [1.65, 0.67, -0.62][kind])
                    .min(vec3(1024., -1.55, 1024.));
                let at = c.p + heading * [2., 0., 1.6][kind] + Y * [-0.48, 0., 0.91][kind];
                let mut grade = 1. - 0.042 * k as f32;
                for t in 0..10 {
                    let q = eye.lerp(at, t as f32 / 9.);
                    let gap = q.y - terrain::rock_top(q.x, q.z);
                    grade += ramp(1., 5.8, gap) * 0.11;
                    if gap < 0.88 {
                        grade = -11.;
                        break;
                    }
                }
                if grade <= best || grade < 0. || !terrain::sphere_clear(eye, 0.73) {
                    continue;
                }
                if !(1..=8).all(|j| terrain::sphere_clear(eye + heading * (j as f32 * 0.70), 0.53))
                {
                    continue;
                }
                best = grade;
                c.eye = eye;
                c.at = at;
            }
            if best < 0. {
                continue;
            }
            all.push(c);
            if all.len() - start >= [22, 21, 26][kind] {
                break;
            }
        }
        if std::env::var_os("MOONVEIL_SITES17").is_some() {
            eprintln!(
                "Drift17 seed {seed} kind {kind} count {}",
                all.len() - start
            );
            for c in all[start..].iter().take(4) {
                eprintln!("Drift17 {kind} eye {:?} at {:?}", c.eye, c.at);
            }
        }
    }
    all
}

pub(super) fn view(kind: usize, mut cam: Camera) -> Option<Camera> {
    if kind >= 3 || world::active().generator < 5 {
        return None;
    }
    let catalog = plan();
    let options: Vec<_> = catalog.sites.iter().filter(|c| c.kind == kind).collect();
    let index = options
        .iter()
        .position(|s| s.p.distance_squared(cam.eye) < 22. * 22.)
        .map_or(0, |i| i + 1);
    let c = options
        .iter()
        .cycle()
        .skip(index)
        .take(options.len())
        .find(|s| clearance::swimmable(s.eye, 0.39))?;
    cam.look(c.eye, c.at);
    cam.fov = [66., 65., 71.][kind];
    Some(cam)
}

// Feed into the existing alignment, fear, hunting and obstacle solver. An
// individual can quit the feeding lane while pursuing prey or taking cover.
#[allow(clippy::too_many_arguments)]
pub(super) fn steer(
    cam: Camera,
    p: Vec3,
    dir: Vec3,
    t: f32,
    length: f32,
    species: SpeciesId,
    dolphin: bool,
    goal: &mut Vec3,
) {
    if p.distance_squared(cam.eye) > 62. * 62. || length > 4.6 {
        return;
    }
    // Never start an expensive survey on the simulation thread. A streamed
    // site has already installed a broad phase index for this world.
    let Ok(active) = PLAN.try_read() else {
        return;
    };
    let Some(s) = active.as_ref() else {
        return;
    };
    let indices = &s.cells[bin(p)];
    if indices.is_empty() || s.spec != world::active() {
        return;
    }
    for &i in indices {
        let b = s.sites[i];
        let delta = p - b.p;
        let r2 = delta.length_squared();
        if r2 > 16. * 16. || delta.y.abs() > 6.7 {
            continue;
        }
        let side = b.cross();
        let lane = delta.dot(side);
        let along = delta.dot(b.flow);
        let inc = dir.dot(b.flow);
        let shift = length * 317.;
        let school = matches!(species, SpeciesId::Sardine | SpeciesId::Bream);
        let key = b.phase;
        let (target, influence) = match b.kind {
            INLET if length < 0.66 => {
                // A tide pulse brings edible wrack down the channel.
                // Juveniles venture out in staggered runs, then shelter
                // on whichever bank is nearest when the flow slackens.
                let pulse = (0.38 * t + key + along * 0.29 + shift.sin() * 0.53).sin();
                let edge = if lane > 0. { 1. } else { -1. };
                let feed = ramp(-0.19, 0.81, pulse);
                let u = (along * 0.63 + 1.8 * feed + shift.sin() * 0.64).clamp(-6.5, 7.1);
                let root = b.axis(u) + side * (edge * (1.82 - 1.51 * feed));
                (
                    root + Y * (-0.44 + feed * 0.71 + 0.34 * (shift + t).cos()),
                    0.76,
                )
            }
            FRONT if length < 0.57 && school => {
                // Successive waves of bait move across the line of salps.
                // A following predator naturally splits this path in two.
                let crossing = (key + t * 0.40 + 0.25 * inc).sin();
                let offset = 0.7 * (shift + t * 0.6).sin();
                let u = (crossing * 5.96 + offset + 0.19 * along).clamp(-7., 7.);
                let bank = (t * 0.75 - 0.72 * crossing + key + 0.44 * shift.sin()).cos();
                (
                    b.axis(u) + side * (1.17 * bank) + Y * (0.57 * offset + 0.68 * bank),
                    0.89,
                )
            }
            FRONT if dolphin || matches!(species, SpeciesId::Shark | SpeciesId::Bonito) => {
                // Hunters approach across the stream, slightly ahead
                // of the bait. Real hunt targets supersede this cue.
                let beat = t * 0.4 + key;
                (
                    b.axis((beat + 0.8).sin() * 5.1) + side * 5.4 * (beat * 1.6).cos()
                        - Y * (0.89 + beat.cos()),
                    0.73,
                )
            }
            RAFT if length < 0.68 => {
                // The shaded side of each torn mat is a temporary shelter.
                let lee = (key + 0.31 * t + shift.sin() * 0.38).sin();
                let u = 2.95 * lee + 0.92 * shift.sin();
                let rim = if lane < 0. { -1. } else { 1. };
                (
                    b.axis(u)
                        + side * (rim * (1.18 + 0.84 * (0.69 * t + shift).sin()))
                        + Y * (0.46 + 0.53 * (shift + 0.81 * t).cos()),
                    0.74,
                )
            }
            RAFT if length > 1.13 && length < 2.45 => {
                let scan = key + 0.39 * t;
                (
                    b.axis(4.7 * scan.cos()) + side * 2.7 * (scan * 1.7).sin()
                        - Y * (1.02 + 0.76 * scan.sin()),
                    0.61,
                )
            }
            _ => continue,
        };
        // Falloff at the halo boundary also protects routes of larger
        // schools passing just outside the influence of the current.
        let weight = influence * ramp(225., 40., r2) * ramp(6.7, 2.4, delta.y.abs());
        *goal = goal.lerp(target.with_y(target.y.min(-1.13 - 0.56 * length)), weight);
        return;
    }
}

fn school(
    m: &mut Mesh,
    g: &mut Rng,
    kind: usize,
    p: Vec3,
    count: usize,
    size: f32,
    radius: f32,
    speed: f32,
) {
    let turn = speed / radius * if g.chance(0.5) { 1. } else { -1. };
    let start = g.f32() * TAU;
    for i in 0..count {
        let u = i as f32 / (count.max(2) - 1) as f32;
        let depth = g.sym() * radius * 0.19 + (u * 4.73).sin() * radius * 0.08;
        let a = start + u * 1.9 + 0.19 * g.sym();
        shoal::migrant(
            m,
            kind,
            p + Y * depth,
            a,
            radius * (1. + g.sym() * 0.29),
            turn,
            size * g.range(0.77, 1.12),
        );
    }
}
fn recruits(m: &mut Mesh, b: Bed) {
    let mut g = Rng::new(b.key ^ 0x6a7c2c);
    match b.kind {
        INLET => {
            let n = 10 + g.below(8);
            let species = [0, 4, 6][g.below(3)];
            school(m, &mut g, species, b.axis(0.), n, 0.23, 1.18, 0.47);
            let p = b.axis(3.47) + b.cross() * 1.16;
            if terrain::sphere_clear(p, 0.93) {
                school(m, &mut g, 2, p, 7, 0.16, 0.89, 0.37);
            }
            let p = b.axis(-2.4) - b.cross() * 2.;
            if terrain::sphere_clear(p, 0.88) {
                school(m, &mut g, 3, p, 1, 0.69, 1.12, 0.48);
            }
        }
        FRONT => {
            let n = 46 + g.below(24);
            school(m, &mut g, 7, b.axis(0.), n, 0.272, 2.73, 0.93);
            let dolphin = g.chance(0.76);
            for side in [-1., 1.] {
                let p = b.axis(side * 2.7) + b.cross() * (side * 3.19) - Y * 0.45;
                if terrain::sphere_clear(p, 2.2) {
                    school(
                        m,
                        &mut g,
                        if dolphin { shoal::DOLPHIN_KIND } else { 8 },
                        p,
                        1,
                        2.16,
                        4.9,
                        2.1,
                    );
                    if !dolphin {
                        break;
                    }
                }
            }
            let p = b.axis(5.6) - Y * 1.2;
            if terrain::sphere_clear(p, 1.8) {
                school(m, &mut g, 5, p, 3, 0.61, 2., 1.23);
            }
        }
        _ => {
            let n = 11 + g.below(9);
            school(m, &mut g, 2, b.p, n, 0.29, 1.68, 0.46);
            let p = b.axis(-3.12) + b.cross() * 2.21 - Y * 0.31;
            if terrain::sphere_clear(p, 1.55) {
                school(m, &mut g, 7, p, 12, 0.21, 1.44, 0.7);
            }
            let p = b.axis(0.) - Y * 1.15 + b.cross() * 1.2;
            if terrain::sphere_clear(p, 4.5) {
                shoal::raft_seal(m, p, b.key ^ 0x1ea572);
            }
        }
    }
}

fn rgb(hex: u32) -> Vec3 {
    vec3(
        (hex >> 16) as f32,
        ((hex >> 8) & 255) as f32,
        (hex & 255) as f32,
    ) / 255.
}
#[derive(Clone, Copy)]
struct Skin {
    mat: f32,
    phase: f32,
    angle: f32,
}
impl Skin {
    fn drifting(b: Bed, mat: f32, phase: f32) -> Self {
        Self {
            mat,
            phase,
            angle: b.flow.z.atan2(b.flow.x),
        }
    }
    fn point(self, m: &mut Mesh, p: Vec3, n: Vec3, color: Vec3, u: f32, t: f32) {
        let rooted = self.mat < 30.;
        let movement = if rooted { 0.17 * t * t } else { self.angle };
        m.v(p, n, color, self.mat, if rooted { 0.85 } else { t * t });
        m.motion([u, t, self.phase, movement]);
    }
}
fn bridge(m: &mut Mesh, start: u32, stride: u32) {
    for j in 0..stride - 1 {
        let a = start + j;
        m.quad(a - stride, a - stride + 1, a + 1, a);
    }
}
// A corrugated lamina with an actual keel. Draw the left and right edges
// with a different wavelength to keep the vanes from fluttering in lockstep.
#[allow(clippy::too_many_arguments)]
fn blade(
    m: &mut Mesh,
    skin: Skin,
    root: Vec3,
    delta: Vec3,
    bow: Vec3,
    width: Vec3,
    base: Vec3,
    tip: Vec3,
    phase: f32,
    rings: usize,
) {
    let turn = phase.sin() * 1.09;
    let span = width.length();
    let axis = width.normalize_or(Vec3::X);
    let hinge = delta.normalize_or(Y);
    let rib = axis.cross(hinge).normalize_or(Y);
    let count = if rings > 8 { 7 } else { 5 };
    for i in 0..=rings {
        let t = i as f32 / rings as f32;
        let sin = (std::f32::consts::PI * t).sin().max(0.);
        let mid = root
            + delta * t
            + bow * (4. * t * (1. - t))
            + rib * (span * 0.29 * sin * (8.3 * t + phase).sin());
        let tangent = (delta + bow * (4. - 8. * t)).normalize_or(hinge);
        let tilt = turn * t + 0.39 * (7.4 * t + phase).sin();
        let across = (axis * tilt.cos() + rib * tilt.sin()).normalize_or(axis);
        let n = across.cross(tangent).normalize_or(rib);
        let belly = (0.041 + sin.powf(0.66)) * (0.86 + 0.21 * t);
        let start = m.vtx.len() as u32;
        let dye = base.lerp(tip, 0.12 + 0.81 * t);
        for j in 0..count {
            let u = 2. * j as f32 / (count - 1) as f32 - 1.;
            let wave = 19.3 * t + phase + 1.73 * u;
            let fringe = u.powi(2);
            // Thin, worn edges split at different distances down each
            // side of an older blade. Keep the central rib continuous.
            let fray = if skin.mat == 80. && rings > 10 {
                let bite = (29.4 * t + phase + u * 2.8).sin().max(0.).powi(7);
                0.37 * bite * fringe * ramp(0.4, 0.72, t)
            } else {
                0.
            };
            let hem = 1. + fringe * (0.14 * wave.sin() + 0.06 * (wave * 1.96).sin()) - fray;
            let pleat = 0.36 * fringe * wave.cos() - 0.27 * fringe + 0.085 * (1. - u.abs()).powi(5);
            let p = mid + (across * (u * hem) + n * pleat) * (span * belly);
            let normal = (n + across * u * (0.58 - 0.74 * wave.cos())).normalize_or(n);
            let col = dye.lerp(rgb(0xb66b22), fray)
                * (0.89 + 0.22 * fringe + 0.26 * (1. - u.abs()).powi(4));
            skin.point(m, p, normal, col, u, t);
        }
        if i != 0 {
            bridge(m, start, count);
        }
    }
}

// Pneumatocysts and feeding barrels use the same revolved profile.
// A clear band between each pair of hoops lets the ribbing read in motion.
fn float(m: &mut Mesh, skin: Skin, centre: Vec3, dir: Vec3, length: f32, r: f32, dye: Vec3) {
    let dir = dir.normalize_or(Y);
    let a = dir
        .cross(if dir.y.abs() < 0.89 { Y } else { Vec3::X })
        .normalize_or(Vec3::Z);
    let b = dir.cross(a);
    let salp = skin.mat == 82.;
    let rows = if salp { 10 } else { 6 };
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let v = t * 2. - 1.;
        let (l, rr) = if salp {
            let band = if j % 2 == 0 { 1. } else { 0.8 };
            (v, band * (1. - v.powi(4) * 0.68))
        } else {
            (v, (1. - v * v).max(0.).sqrt())
        };
        let start = m.vtx.len() as u32;
        for i in 0..=8 {
            let u = i as f32 / 8.;
            let (s, c) = (u * TAU).sin_cos();
            let radial = a * c + b * s;
            let p = centre + dir * (l * length) + radial * (r * rr);
            let n = (radial * rr + dir * (v * r / length)).normalize_or(dir);
            let warm = if salp && (i == 2 || i == 3) && j > 3 && j < 8 {
                rgb(0xffad45)
            } else {
                dye
            };
            let col = warm
                * (if salp && j % 2 == 0 {
                    1.29
                } else {
                    0.7 + 0.45 * t + 0.12 * c
                });
            skin.point(m, p, n, col, 2. * u - 1., t);
        }
        if j != 0 {
            bridge(m, start, 9);
        }
    }
}
fn stem(m: &mut Mesh, skin: Skin, nodes: &[Vec3], r: f32, col: Vec3) {
    let mut across = (nodes[1] - nodes[0]).cross(Y).normalize_or(Vec3::X);
    for (j, &p) in nodes.iter().enumerate() {
        let t = j as f32 / (nodes.len() - 1) as f32;
        let tail = nodes[(j + 1).min(nodes.len() - 1)] - nodes[j.saturating_sub(1)];
        let tangent = tail.normalize_or(Y);
        let side = tangent.cross(across).normalize_or(Vec3::Z);
        across = side.cross(tangent).normalize_or(across);
        let start = m.vtx.len() as u32;
        for k in 0..=6 {
            let u = k as f32 / 6.;
            let (s, c) = (u * TAU).sin_cos();
            let n = across * c + side * s;
            skin.point(
                m,
                p + n * r * (1. - 0.71 * t),
                n,
                col * (0.74 + t * 0.4),
                2. * u - 1.,
                t,
            )
        }
        if j != 0 {
            bridge(m, start, 7)
        }
    }
}
fn attached(m: &Mesh, p: Vec3, h: f32) -> bool {
    if p.y + h > -1.1 {
        return false;
    }
    !m.blocks
        .iter()
        .chain(&m.soft)
        .any(|(q, r)| q.distance_squared(p + Y * (h * 0.46)) < (r + 0.42 * h).powi(2))
}

fn lagoon_bank(m: &mut Mesh, b: Bed, g: &mut Rng) {
    // An eelgrass fan on the inside of each bend. The outside bank
    // retreats into isolated shoots and long open runs of bare sand.
    let cross = b.cross();
    for side in [-1., 1.] {
        for i in 0..9 {
            let u = (i as f32 - 4.) * 2.03 + g.sym() * 1.2;
            let bend = (b.phase + 0.45 * u).sin() * side;
            if bend < -0.56 && g.chance(0.66) {
                continue;
            }
            let pos = b.axis(u) + cross * side * g.range(1.72, 3.3);
            let size = g.range(0.53, 1.12) + 0.29 * bend;
            let n = 3 + g.below((size * 11.) as usize + 2);
            let gold = g.chance(0.21);
            let hue = if gold {
                rgb(0xf3bd54)
            } else {
                rgb(0xb9ee5a).lerp(rgb(0x2ce7b3), g.f32())
            };
            let base = if gold { rgb(0xa13936) } else { rgb(0x0d5342) };
            for _ in 0..n {
                let q = pos + (b.flow * g.sym() * 1.53 + cross * g.sym() * 0.77) * size;
                let (p, normal) = terrain::bed_contact(q.x, q.z);
                let h = size * g.range(0.37, 1.04);
                if (p.y - b.p.y + 1.62).abs() > 2.8 || normal.y < 0.77 || !attached(m, p, h) {
                    continue;
                }
                let skin = Skin {
                    mat: if gold { 25. } else { 29. },
                    phase: g.f32(),
                    angle: 0.,
                };
                for k in 0..4 + g.below(5) {
                    let d = horiz(k as f32 * 2.399 + skin.phase * TAU);
                    let s = h * g.range(0.51, 1.1);
                    let root = p - normal * 0.045;
                    let delta = (d * 0.38 + b.flow * 0.41 + Y * g.range(0.46, 0.89)) * s;
                    let bow = (normal * 0.17 - b.flow * 0.12) * s;
                    blade(
                        m,
                        skin,
                        root,
                        delta,
                        bow,
                        d.cross(Y) * s * g.range(0.048, 0.119),
                        base,
                        hue,
                        TAU * g.f32(),
                        7,
                    );
                }
            }
        }
    }
    // Pale leaders show where the runners are spreading downstream.
    // Grow them in a broken crescent that traces the submerged lip on
    // either side. A second stream leaves established fans undisturbed.
    let mut edges = Rng::new(b.key ^ 0x7269676874);
    for side in [-1., 1.] {
        let centre = edges.sym() * 2.73;
        let inner = (b.phase + centre * 0.45).sin() * side;
        let runs = if inner > 0. { 4 } else { 2 };
        for _ in 0..runs {
            let u0 = centre + edges.sym() * 4.;
            let span = edges.range(1.2, 3.6);
            let bank = side * edges.range(1.41, 2.82);
            let old = edges.chance(0.38);
            let hue = if old { rgb(0xe7bd49) } else { rgb(0x88e138) };
            let skin = Skin {
                mat: 29.,
                angle: 0.,
                phase: edges.f32(),
            };
            for j in 0..12 {
                let t = (j as f32 + edges.sym() * 0.21) / 11.;
                let u = u0 + (t - 0.5) * span;
                let crest = (t * 3.14159).sin().max(0.);
                let q = b.axis(u) + cross * (bank + 0.39 * crest * side + edges.sym() * 0.3);
                let (p, normal) = terrain::bed_contact(q.x, q.z);
                let h = edges.range(0.5, 1.31) * (0.47 + 0.64 * crest);
                if normal.y < 0.64 || (p.y - b.p.y + 1.62).abs() > 2.5 || !attached(m, p, h) {
                    continue;
                }
                for k in 0..4 {
                    let d = horiz(2.399 * k as f32 + u);
                    let l = h * edges.range(0.7, 1.16);
                    let axis = b.flow * 0.43 + d * 0.32 + Y * edges.range(0.72, 1.12);
                    let base = if old { rgb(0x713b0d) } else { rgb(0x125829) };
                    let tip = hue.lerp(rgb(0xd9fe7a), 0.26 + 0.51 * t);
                    blade(
                        m,
                        skin,
                        p - normal * 0.044,
                        axis * l,
                        (normal * 0.155 - b.flow * 0.28) * l,
                        d.cross(Y) * l * edges.range(0.024, 0.071),
                        base,
                        tip,
                        edges.f32() * TAU,
                        11,
                    );
                }
            }
        }
    }
    // Loose ribbons catch the incoming tide between the banks. A small
    // number of broad, folded blades remain legible at swimming distance.
    for patch in 0..6 {
        let u = (patch as f32 - 2.5) * 2.6 + g.sym() * 0.39;
        let p = b.axis(u) + cross * g.sym() * 0.68 - Y * g.range(0.12, 0.6);
        if !terrain::sphere_clear(p, 0.81) {
            continue;
        }
        let phase = (b.phase + 0.26 * u) / TAU;
        for _ in 0..2 + g.below(5) {
            let root = p + cross * (g.sym() * 0.41) + Y * (g.sym() * 0.23);
            let d = (b.flow + cross * g.sym() * 0.42).normalize();
            let skin = Skin::drifting(b, 81., phase + g.sym() * 0.044);
            let l = g.range(0.18, 0.62);
            blade(
                m,
                skin,
                root,
                d * l,
                (Y * 0.14 + cross * g.sym() * 0.27) * l,
                d.cross(Y) * l * 0.089,
                rgb(0x56771a),
                rgb(0xf9d969),
                g.f32() * TAU,
                7,
            );
        }
    }
}

fn feeding_front(m: &mut Mesh, b: Bed, g: &mut Rng) {
    // Salps feed in chains in a concentrated upwelling. The two rows use
    // alternating siphons. Their long axes rotate gradually along the strand.
    let side = b.cross();
    let n = 4 + g.below(5);
    for k in 0..n {
        let u = ((k as f32 / (n - 1) as f32) - 0.5) * 15.7 + g.sym() * 0.67;
        let p = b.axis(u) + side * g.range(0.47, 1.58) + Y * g.range(-1.14, 1.27);
        if !terrain::sphere_clear(p, 1.24) {
            continue;
        }
        let phase = b.phase + u * 0.15;
        let skin = Skin::drifting(b, 82., phase / TAU);
        let size = g.range(0.037, 0.071);
        let angle = g.range(-0.95, 0.95);
        let run = b.flow * angle.cos() + Y * angle.sin();
        let bend = run.cross(side).normalize_or(Y);
        let count = 6 + g.below(11);
        let mut tract = Vec::with_capacity(count);
        let turns = 3.14 + 1.77 * phase.cos();
        for i in 0..count {
            let t = i as f32 / (count - 1) as f32;
            // A colony buds at the tail, leaving smaller zooids more
            // closely packed there. Curve the strand as a continuous
            // body before placing oppositely directed siphons along it.
            let trail = if k % 2 == 0 { t } else { 1. - t };
            let arc = trail - 0.21 * trail.powi(3);
            let s = if k % 2 == 0 { arc - 0.395 } else { 0.395 - arc } * count as f32 * size * 2.16;
            let theta = phase + turns * t + 0.37 * (4. * t + phase).sin();
            let ring = side * theta.cos() + bend * theta.sin();
            let q = p
                + run * s
                + bend * (0.31 * (s * 2.16 + phase).sin())
                + ring * size * 0.96
                + side * (0.23 * (s * 3. + phase * 1.53).cos());
            tract.push(q);
            let sleeve = rgb(0x3b86b3).lerp(rgb(0x7beace), trail);
            let size = size
                * (1.2 - 0.66 * trail * trail)
                * (1. + 0.072 * (i as f32 * 7.71 + phase).cos());
            for j in 0..2 {
                let handed = if j == 0 { 1. } else { -1. };
                let jaw = (run * handed + ring * 0.73).normalize();
                let centre = q + ring * handed * size * 0.72 + run * (j as f32 * size * 0.63);
                float(m, skin, centre, jaw, size * 1.31, size * 0.66, sleeve);
            }
        }
        stem(m, skin, &tract, size * 0.31, rgb(0x68aac6));
    }
    // Sparse hydroid fans on the sheltered rock behind the moving wall.
    // Out over a true drop the chains are the only growth in midwater.
    for _ in 0..13 {
        let q = b.axis(g.range(-10., 10.)) + side * g.range(-3.2, 4.8);
        let (p, n) = terrain::bed_contact(q.x, q.z);
        if p.y < b.p.y - 10. || p.y > b.p.y - 2.03 || n.y < 0.57 || !attached(m, p, 1.38) {
            continue;
        }
        let skin = Skin {
            mat: 28.,
            phase: g.f32(),
            angle: 0.,
        };
        let height = g.range(0.66, 1.85);
        let tone = rgb(0xfead5b).lerp(rgb(0xff4c72), g.f32());
        for k in 0..7 {
            let d = k as f32 / 3. - 1.;
            let h = height * g.range(0.69, 1.);
            let delta = (n * (1. - 0.43 * d.abs()) + b.flow * d * 0.67) * h;
            blade(
                m,
                skin,
                p - n * 0.03,
                delta,
                (n * 0.12 + side * 0.19) * h,
                b.flow * h * 0.063,
                rgb(0xaa294a),
                tone,
                g.f32() * TAU,
                10,
            );
        }
    }
}

fn canopy(m: &mut Mesh, b: Bed, g: &mut Rng) {
    // An old twisted stipe supports pairs of buoyant floats. The outer
    // laminae tear first and dip in a staggered curtain from the lee edge.
    let side = b.cross();
    let vein = Skin::drifting(b, 80., b.phase / TAU);
    let gas = Skin { mat: 80.25, ..vein };
    let tint = rgb(0xd3a51b).lerp(rgb(0xa7d234), g.f32());
    for k in 0..8 + g.below(4) {
        let h = if k < 4 {
            g.range(0.83, 1.24)
        } else {
            g.range(0.51, 0.92)
        };
        let u = if k < 4 {
            (k as f32 - 1.5) * 2.66
        } else {
            g.range(-9.6, 7.7)
        };
        let root = (b.axis(u) + side * g.range(-1.64, 1.51)).with_y(-g.range(1.12, 1.64));
        if !terrain::sphere_clear(root, 2.35) {
            continue;
        }
        let axis = (b.flow + side * g.sym() * 0.73).normalize();
        let across = axis.cross(Y);
        let reach = g.range(2.3, 4.2) * h;
        let offset = g.sym();
        let tip = tint.lerp(rgb(0xffdf6d), g.range(0.0, 0.54));
        let base = rgb(0x24511e).lerp(rgb(0x896722), g.f32());
        let mut spine = Vec::new();
        for j in 0..=14 {
            let t = j as f32 / 14.;
            let bend = (offset * 4.5 + 7.4 * t).sin();
            let node = root + axis * (reach * (t - 0.4)) + across * (bend * 0.41)
                - Y * (0.025 + 0.16 * bend + 0.29 * (t - 0.5).powi(2));
            spine.push(node);
            if j % 3 == 0 || j == 14 {
                continue;
            }
            let out = if j % 2 == 0 { 1. } else { -1. };
            let d = (across * out + axis * (0.28 + 0.78 * t)).normalize();
            let bulb = node + d * 0.054 * h;
            float(m, gas, bulb, d, 0.107 * h, 0.059 * h, rgb(0xd58a20));
            let drop = if j == 1 || j == 13 {
                g.range(0.7, 1.51)
            } else {
                g.range(0.12, 0.64)
            };
            let l = h * g.range(0.94, 2.1);
            let height = h * drop;
            let delta = d * l - Y * height;
            let blade_tip = tip.lerp(rgb(0x7fc545), g.f32() * 0.52);
            blade(
                m,
                vein,
                bulb,
                delta,
                axis * (0.31 * l) + Y * (0.21 * height),
                (d.cross(Y) + Y * g.sym() * 0.54).normalize() * l * g.range(0.094, 0.205),
                base,
                blade_tip,
                g.f32() * TAU,
                16,
            );
        }
        stem(m, vein, &spine, h * 0.054, rgb(0xa47823));
        // The torn end carries a tuft of fine red algae.
        let p = spine[0];
        for j in 0..5 {
            let d = horiz(2.399 * j as f32 + offset);
            let tail = h * g.range(0.5, 1.47);
            let delta = (d * 0.28 - Y + axis * 0.37) * tail;
            blade(
                m,
                vein,
                p,
                delta,
                d * tail * 0.19,
                d.cross(Y) * tail * 0.051,
                rgb(0x84312b),
                rgb(0xf78a50),
                8.1 * g.sym(),
                9,
            );
        }
    }
}

pub(super) fn populate(m: &mut Mesh, i: i32, j: i32, seed: u64) {
    if world::active().generator < 5 || !(-16..16).contains(&i) || !(-16..16).contains(&j) {
        return;
    }
    let sites = plan();
    if sites.spec.seed != seed {
        return;
    }
    let cell = ((i + 16) + 32 * (j + 16)) as usize;
    for &index in &sites.cells[cell] {
        let b = sites.sites[index];
        if bin(b.p) != cell {
            continue;
        }
        let mut g = Rng::new(b.key ^ 0x67726f77);
        let v = m.vtx.len();
        let n = m.swimmers.len();
        match b.kind {
            INLET => lagoon_bank(m, b, &mut g),
            FRONT => feeding_front(m, b, &mut g),
            _ => canopy(m, b, &mut g),
        }
        let vertices = m.vtx.len() - v;
        recruits(m, b);
        if std::env::var_os("MOONVEIL_SITES17").is_some() {
            eprintln!(
                "Drift17 stream {} {:?} verts {} swimmers {}",
                b.kind,
                b.p,
                vertices,
                m.swimmers.len() - n
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_bank_ownership_and_approach_halos() {
        assert_eq!(bin(vec3(-0.01, -1., -0.01)), 495);
        assert_eq!(bin(vec3(0., -1., 0.)), 528);
        assert_eq!(bin(vec3(-998.9, -8., 998.9)), 992);
    }
    #[test]
    fn drifting_forms_have_finite_normals_and_one_winding_per_face() {
        let mut m = Mesh::default();
        let skin = Skin {
            mat: 80.,
            angle: 1.5,
            phase: 0.27,
        };
        let red = rgb(0xff5577);
        blade(
            &mut m,
            skin,
            Vec3::ZERO,
            Y,
            vec3(0.13, 0., 0.21),
            Vec3::Z * 0.15,
            red,
            Vec3::ONE,
            0.92,
            13,
        );
        float(
            &mut m,
            Skin { mat: 82., ..skin },
            Vec3::ZERO,
            Y,
            0.15,
            0.09,
            red,
        );
        stem(&mut m, skin, &[Vec3::ZERO, Y, Vec3::Z + Y], 0.04, red);
        assert!(m
            .vtx
            .iter()
            .all(|v| Vec3::from(v.p).is_finite() && Vec3::from(v.n).is_normalized()));
        assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
        assert_eq!(m.idx.len(), 6 * (13 * 6 + 10 * 8 + 2 * 6));
    }
}
