//! The same coordinates define the shore, buried passages, masonry and travel views.
//! Everything fits inside the resident collision grid, including the outer blend.
use super::*;
use crate::util::{smoothstep as ramp, Rng};
use std::f32::consts::TAU;
#[derive(Clone, Copy)]
pub(super) struct Island {
    pub o: Vec3,
    pub a: Vec3,
    pub b: Vec3,
    pub phase: f32,
    pub rim: f32,
    pub bowl: f32,
    pub id: usize,
    pub seed: u64,
    // Radius includes the submerged fringe. Keep construction coordinates
    // in metres so passages, buildings and collision geometry agree.
    radius: f32,
    pub mass: f32,
    pub modern: bool,
    /// Zero for worlds through Shoals 23. Low bits choose a gallery
    /// network and the rest are independent dimensions within that plan.
    pub cave: u32,
    pub strike: Vec2,
}
pub(super) const MAX_ISLANDS: usize = 5;

#[derive(Clone, Copy)]
pub(super) struct Islands {
    count: usize,
    data: [Island; MAX_ISLANDS],
}
impl std::ops::Deref for Islands {
    type Target = [Island];
    fn deref(&self) -> &[Island] {
        &self.data[..self.count]
    }
}
impl IntoIterator for Islands {
    type Item = Island;
    type IntoIter = std::iter::Take<std::array::IntoIter<Island, MAX_ISLANDS>>;
    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter().take(self.count)
    }
}
impl Islands {
    pub fn map<R>(self, f: impl FnMut(Island) -> R) -> Vec<R> {
        self.into_iter().map(f).collect()
    }
}
fn base(seed: u64, id: usize) -> Island {
    let flip = if world::mix(seed ^ 8673) & 1 == 0 {
        1.
    } else {
        -1.
    };
    let mut r = Rng::new(world::key(seed, 0x49534c414e44, 0, 0, id as u64));
    let sign = if id == 0 { 1. } else { -1. };
    let o = vec3(
        sign * flip * r.range(148., 171.),
        0.,
        sign * r.range(151., 170.),
    );
    let (s, c) = (TAU * r.f32()).sin_cos();
    Island {
        o,
        a: vec3(c, 0., s),
        b: vec3(-s, 0., c),
        phase: r.f32() * TAU,
        rim: r.range(50., 57.),
        bowl: r.range(17., 21.),
        id,
        seed,
        radius: 80.,
        mass: 0.5,
        modern: false,
        cave: 0,
        strike: vec2(1., 0.),
    }
}

// The inhabited coast has to fit around the old bay, its underwater
// fairways and the abyss dive. This is a distance in world metres from
// the nearest boundary. The inner eight metres always stay underwater.
fn clearance(x: f32, z: f32) -> f32 {
    let bay = (x - x.clamp(-80., 80.)).hypot(z - z.clamp(-70., 75.));
    let cave = (x - 91.).hypot(z - 51.) - 25.;
    let dive = (x - 215.).hypot(z - 217.) - 9.;
    bay.min(cave).min(dive).min(252. - x.abs().max(z.abs()))
}

fn layout(seed: u64, modern: bool) -> Islands {
    let mut list = Islands {
        count: 2,
        data: std::array::from_fn(|i| base(seed, i)),
    };
    if !modern {
        return list;
    }
    let count = 1 + (world::mix(seed ^ 0x41544f4c4c) % MAX_ISLANDS as u64) as usize;
    list.count = count;
    let mut g = Rng::new(world::mix(seed ^ 0x4641554c544c494e));
    // A randomized packing around the protected bay. Some worlds gather
    // close around a single shore, others leave wide tracts of open water.
    let spread = g.range(-0.94, 0.83);
    let mut centers = [Vec3::ZERO; MAX_ISLANDS];
    let mut placed = 0;
    for _ in 0..12 {
        placed = 0;
        for i in 0..count {
            let mut best = f32::NEG_INFINITY;
            for _ in 0..88 {
                let angle = g.f32() * TAU;
                let (s, c) = angle.sin_cos();
                let p = vec3(c, 0., s) * (g.range(137., 171.9) / c.abs().max(s.abs()));
                if clearance(p.x, p.z) < 80.1 {
                    continue;
                }
                let gap = centers[..i]
                    .iter()
                    .map(|a| a.distance(p))
                    .fold(512., f32::min);
                if gap < 160.75 {
                    continue;
                }
                let score = g.f32() + spread * (gap - 160.) / 117.;
                if score > best {
                    best = score;
                    centers[i] = p;
                }
            }
            if !best.is_finite() {
                break;
            }
            placed += 1;
        }
        if placed == count {
            break;
        }
    }
    if placed != count {
        // A finite deterministic fallback for a crowded sample.
        centers = [
            vec3(-166., 0., -166.),
            vec3(0., 0., -166.),
            vec3(166., 0., -166.),
            vec3(-166., 0., 0.),
            vec3(-166., 0., 166.),
        ];
        for p in &mut centers {
            p.x += g.sym() * 2.;
            p.z += g.sym() * 2.;
        }
    }
    // Long erosion histories produce skerries; broad plates grow ridges
    // down-strike into the sea. Give the roomiest site the largest plate.
    let mut room = [0.; MAX_ISLANDS];
    let mut order = [0, 1, 2, 3, 4];
    for (i, &p) in centers[..count].iter().enumerate() {
        room[i] = centers[..count]
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, q)| 0.5 * p.distance(*q) - 0.25)
            .fold(115., f32::min);
    }
    order[..count].sort_by(|&i, &j| room[j].total_cmp(&room[i]));
    for (rank, &i) in order[..count].iter().enumerate() {
        let m = &mut list.data[i];
        m.o = centers[i];
        m.modern = true;
        let fraction = rank as f32 / (count - 1).max(1) as f32;
        m.mass = (1. - fraction + g.sym() * 0.12).clamp(0., 1.);
        m.radius = room[i].min(80. + 35. * m.mass);
        let axis = if m.o.x.abs() > m.o.z.abs() {
            Vec3::Z
        } else {
            Vec3::X
        };
        let tilt = g.range(-0.38, 0.38);
        let along =
            (axis + tilt * axis.cross(Vec3::Y)).normalize() * if g.chance(0.5) { 1. } else { -1. };
        m.strike = vec2(along.dot(m.a), along.dot(m.b));
    }
    list
}

fn with_map<R>(seed: u64, generator: u32, f: impl FnOnce(&Islands) -> R) -> R {
    use std::cell::RefCell;
    thread_local! {
        static MAP:RefCell<Option<(u64,u32,Islands)>>=const{RefCell::new(None)};
    }
    MAP.with(|cache| {
        let mut item = cache.borrow_mut();
        if !matches!(&*item,Some((s,gen,_)) if (*s,*gen)==(seed,generator)) {
            let mut map = layout(seed, generator >= 10);
            if generator >= 11 {
                // Deal the cave plans from a different permutation than the
                // coastline. A mesa can have any plan, but two islands in
                // this world cannot draw the same network.
                let card = world::mix(seed ^ 0x4641554c5453);
                for m in &mut map.data[..map.count] {
                    let i = (card % 5 + m.id as u64 * (1 + ((card >> 24) & 3))) % 5;
                    let roll = world::key(seed, 0x5641554c54, m.id as i32, 0, 0);
                    m.cave = (roll as u32 & !7) | (i as u32 + 1);
                }
            }
            *item = Some((seed, generator, map));
        }
        f(&item.as_ref().unwrap().2)
    })
}
pub(super) fn islands_for(seed: u64, generator: u32) -> Islands {
    with_map(seed, generator, |m| *m)
}
pub(super) fn islands(seed: u64) -> Islands {
    islands_for(seed, world::active().generator)
}
fn near_for(seed: u64, generator: u32, x: f32, z: f32) -> Option<Island> {
    if x.abs().max(z.abs()) >= 252. || (x.abs() < 68. && z.abs() < 70.) {
        return None;
    }
    with_map(seed, generator, |isles| {
        isles
            .iter()
            .find(|m| {
                (x - m.o.x).powi(2) + (z - m.o.z).powi(2) < m.radius * m.radius
                    && (generator < 10 || m.radius <= 80. || clearance(x, z) > 0.)
            })
            .copied()
    })
}
pub(super) fn near(seed: u64, x: f32, z: f32) -> Option<Island> {
    near_for(seed, world::active().generator, x, z)
}
// Each archipelago samples without replacement. A new address or theme cannot
// reroll the other draws that place the mainland trails and courts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Form {
    Sound,
    Lagoon,
    Narrows,
    Cape,
    Mesa,
}
impl Form {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sound => "Open sound",
            Self::Lagoon => "Lagoon",
            Self::Narrows => "Tidal narrows",
            Self::Cape => "Broken cape",
            Self::Mesa => "High mesa",
        }
    }
}
impl Island {
    pub fn extent(self) -> f32 {
        self.radius
    }
    pub fn margin(self, u: f32, v: f32) -> f32 {
        let p = self.point(u, v, 0.);
        (self.radius - u.hypot(v)).min(clearance(p.x, p.z))
    }
    pub fn form(self) -> Form {
        let code = world::mix(self.seed ^ 0x464f5251);
        let step = 1 + ((code >> 20) & 3);
        [
            Form::Sound,
            Form::Lagoon,
            Form::Narrows,
            Form::Cape,
            Form::Mesa,
        ][((code % 5 + self.id as u64 * step) % 5) as usize]
    }
    pub fn point(self, u: f32, v: f32, y: f32) -> Vec3 {
        self.o + self.a * u + self.b * v + Vec3::Y * y
    }
    pub fn local(self, p: Vec3) -> (f32, f32) {
        let d = p - self.o;
        (d.dot(self.a), d.dot(self.b))
    }
    pub fn stream(self, u: f32) -> f32 {
        let t = (u.abs() - 10.) / 49.;
        (3.35 * (t * 5.3 + self.phase).sin() + 1.18 * (t * 10.2 + self.phase * 2.).sin())
            * ramp(0., 0.23, t)
    }
    pub fn width(self, u: f32) -> f32 {
        4.9 + 0.8 * (u * 0.33 + self.phase).sin() + 1.5 * ramp(13., 1., (u.abs() - 37.).abs())
    }
    pub fn coast(self, u: f32, v: f32) -> f32 {
        let th = v.atan2(u);
        let t = self.phase;
        let r = u.hypot(v);
        let outer = self.rim
            + 4.7 * (3. * th + t).sin()
            + 2.9 * (5. * th - t).cos()
            + 1.2 * (9. * th + t).sin();
        let inner = self.bowl + 2.4 * (2. * th - t).sin() + 1.52 * (5. * th + t).sin();
        let surf = outer - r;
        let lake = r - inner;
        let d = surf.min(lake);
        let grit = (0.7 * u + 0.34 * v).sin() * (0.35 * u - 0.76 * v).cos()
            + 0.5 * (u * 1.71 + t).cos() * (v * 1.53).sin();
        let jagged = (0.24 * u + 0.19 * v + t).sin() * (0.32 * v - t).cos();
        let peaks = 0.5 + 0.32 * (th * 5. + t).sin() + 0.18 * (th * 8. - t).cos();
        let mut y = 0.285 * d
            + 0.095 * grit
            + 0.39 * jagged
            + ramp(1.5, 13., d) * ramp(4., 17., u.abs()) * (2.4 + 9.5 * peaks + 2.1 * jagged);
        // Sand ramps across the low saddles. One end falls away under the quay.
        let trail = ramp(10., 3., u.abs());
        let ramp_y = (0.265 * (r - self.bowl))
            .min((self.rim - r) * 0.27)
            .min(2.5);
        y = y + (ramp_y + 0.042 * grit - y) * trail;
        if v > 0. {
            let deck = ramp(12., 6., u.abs()) * ramp(18., 26., v) * ramp(44., 37., v);
            y += (2.5 - y) * deck;
        }
        let pool = -7.6 - 2.1 * (0.14 * u + t).cos() + (0.55 * jagged + 0.08 * grit);
        y += (pool - y) * ramp(0., -9., lake);
        // Break up the exposed rock above the cave and flood the pool.
        y -= ramp(-2., -17., surf) * 5.;
        let w = self.width(u);
        let line = (v - self.stream(u)).abs();
        let cut = ramp(7., 15., u.abs()) * ramp(72., 60., u.abs()) * ramp(w + 2., w - 1.45, line);
        let channel =
            -6.95 + 0.75 * (u * 0.33 + t).cos() + 0.39 * grit - if u < 0. { 2.35 } else { 0. };
        y + (channel.min(y) - y) * cut
    }
}
pub(super) fn elevation(seed: u64, generator: u32, x: f32, z: f32, original: f32) -> f32 {
    let Some(m) = near_for(seed, generator, x, z) else {
        return original;
    };
    let (u, v) = m.local(vec3(x, 0., z));
    let strength = ramp(80., 64., u.hypot(v));
    if generator >= 7 {
        let y = upland::height(m, generator, u, v);
        let fade = if generator >= 8 {
            ramp(80., 72.5, u.hypot(v))
        } else {
            ramp(80., 68., u.hypot(v))
        };
        let shelf = karst::carve_for(m, u, v, y, generator);
        if generator >= 10 {
            // Large islands taper over a broader shelf. Preserve swimming
            // depth at the mouths and put the final blend well offshore.
            let room = m.margin(u, v);
            let wash = (u * 0.27 + v * 0.11 + m.phase).sin() + 0.59 * (v * 0.39 - u * 0.17).cos();
            let cleared = ramp(0.2, -5.5, shelf) * ramp(4., 13., u.abs()) * ramp(6., 15., v.abs());
            let end = 7.5 + cleared * (12.6 + 3.6 * wash);
            let coast = original + (shelf - original) * ramp(0., end, room);
            // Keep all dry ground ten metres inside the resident grid.
            // The taper starts beyond the last navigable trail shoulder.
            let shore = x.abs().max(z.abs()) + (0.76 * wash + 1.25);
            let apron = coast.min(-1.2 - 0.61 * (shore - 246.).max(0.));
            // The apron ends with this island's influence. Without the
            // second fade the depth jumps at the 252 m boundary.
            return coast + (apron - coast) * ramp(241.8, 246., shore) * ramp(0., 4., room);
        }
        if generator >= 9 {
            // Early, uneven shoaling removes the circular shelf edge. Keep
            // land, beaches and the approach to each sea cave unchanged.
            let relief = (u * 0.27 + v * 0.11 + m.phase).sin() + 0.59 * (v * 0.39 - u * 0.17).cos();
            let edge = ramp(79.8, 58.6 + 5.1 * relief, u.hypot(v));
            let water = ramp(0.1, -5.5, shelf)
                * ramp(4., 13., u.abs())
                * ramp(6., 15., v.abs())
                * ramp(-1., -9., original);
            return original + (shelf - original) * (fade + (edge - fade) * water);
        }
        return original + (shelf - original) * fade;
    }
    original + (m.coast(u, v) - original) * strength
}
// Both resident and streamed stands must honor the same footprint.
pub(super) fn reserved(seed: u64, p: Vec3) -> bool {
    let Some(m) = near(seed, p.x, p.z) else {
        return false;
    };
    let (u, v) = m.local(p);
    if world::active().generator >= 7 && (p.y > 0.2 || karst::reserved(m, u, v)) {
        return true;
    }
    (u.abs() < 6.9 && v.abs() < 71.)
        || (u.abs() < 14.2 && (v.abs() - 31.).abs() < 12.4)
        || (u.abs() > 12. && u.abs() < 69. && (v - m.stream(u)).abs() < 4. && p.y < 1.)
}
pub(super) fn water(seed: u64, p: Vec3, w: &mut [f32; 7]) {
    if let Some(m) = near(seed, p.x, p.z) {
        let (u, v) = m.local(p);
        let t = 0.94 * ramp(71., 50., u.hypot(v));
        let hollow = ramp(10., 3., (v - m.stream(u)).abs()) * ramp(13., 24., u.abs());
        let old = ramp(15., 5., u.abs()) * ramp(-6., -18., v);
        for val in w.iter_mut() {
            *val *= 1. - t;
        }
        w[0] += t * hollow;
        w[1] += t * (1. - hollow) * (1. - old);
        w[6] += t * (1. - hollow) * old;
    }
}
pub(super) const STOPS: [&str; 6] = [
    "Diving quay",
    "Sun cave",
    "Deep passage",
    "Tide sanctuary",
    "Sea gate",
    "Island beach",
];
fn per_island(generator: u32) -> usize {
    match generator {
        0..=6 => 6,
        7 => 6 + upland::COUNT,
        8 => 6 + upland::COUNT + upland::INLAND.len(),
        _ => 6 + upland::COUNT + upland::INLAND.len() + 2,
    }
}
pub(super) fn stops() -> usize {
    let spec = world::active();
    islands(spec.seed).len() * per_island(spec.generator)
}
// Destination groups use the historic order, with each group spanning
// all islands. The original two-island worlds retain every stop index.
const GROUPS: [(usize, usize); 4] = [
    (0, 6),
    (6, upland::COUNT),
    (14, upland::INLAND.len()),
    (20, 2),
];
pub(super) fn stop(id: usize, k: usize) -> usize {
    let n = islands(world::active().seed).len();
    let (first, len) = GROUPS
        .into_iter()
        .find(|&(a, b)| k < a + b)
        .expect("island stop");
    first * n + id * len + (k - first)
}
pub(super) fn decode(idx: usize) -> (usize, usize) {
    let spec = world::active();
    let n = islands(spec.seed).len();
    let idx = idx % (per_island(spec.generator) * n);
    let (first, len) = GROUPS
        .into_iter()
        .find(|&(a, b)| idx < (a + b) * n)
        .unwrap();
    ((idx - first * n) / len, first + (idx - first * n) % len)
}
pub(super) fn view(mut c: Camera, idx: usize) -> Camera {
    let (id, k) = decode(idx);
    let m = islands(world::active().seed)[id];
    if k >= 20 {
        return karst::visit(c, m, k - 20);
    }
    if k >= 14 {
        return upland::inland_view(c, id * upland::INLAND.len() + k - 14);
    }
    if k >= 6 {
        return upland::view(c, id * upland::COUNT + k - 6);
    }
    let path = |u, y| m.point(u, m.stream(u), y);
    let (p, q, land) = match k {
        0 => (m.point(0., 16., 4.12), m.point(3., -13., -3.1), true),
        1 => (path(60., -1.6), path(45., -1.5), false),
        2 => (path(-59., -4.9), path(-43., -4.55), false),
        3 if world::active().generator >= 9 => {
            (m.point(0., -10.4, 0.35), m.point(0., -31., 4.35), false)
        }
        3 => (m.point(0., -9., 0.35), m.point(0., -31., 4.), false),
        4 => (
            m.point(
                0.,
                41.,
                terrain::height(m.point(0., 41., 0.).x, m.point(0., 41., 0.).z) + walking::EYE,
            ),
            m.point(0., 29., 5.),
            true,
        ),
        _ => (
            m.point(0., -m.rim - 9., 0.4),
            m.point(0., -m.rim + 16., 3.),
            false,
        ),
    };
    c.look(p, q);
    if land {
        c.float = false;
        c.motion = Default::default();
        c.motion.foot = true;
        c.eye = p;
    }
    c.fov = 73.;
    c
}

#[cfg(test)]
#[test]
fn offshore_apron_returns_to_the_parent_shelf() {
    let mut covered = 0;
    for seed in [405, 2036, 693417, 12, 403] {
        for arg in (-246..=246).step_by(3) {
            for sign in [-1_f32, 1.] {
                for swap in [true, false] {
                    let point = |d: f32| {
                        if swap {
                            (arg as f32, sign * d)
                        } else {
                            (sign * d, arg as f32)
                        }
                    };
                    let (x, z) = point(251.999);
                    if near_for(seed, 10, x, z).is_none() {
                        continue;
                    }
                    covered += 1;
                    for height in [-37.5, -0.5, 8.] {
                        assert!(
                            (elevation(seed, 10, x, z, height) - height).abs() < 0.001,
                            "offshore seam at {seed} {x} {z}"
                        );
                    }
                }
            }
        }
    }
    assert!(covered > 16);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plates_fill_the_bay_without_intersections_or_truncated_beaches() {
        let mut counts = [0usize; MAX_ISLANDS + 1];
        let mut narrow = f32::MAX;
        let mut broad = 0f32;
        for seed in (0..256).chain([405, 693417, 2036, u64::MAX]) {
            let map = islands_for(seed, 10);
            counts[map.len()] += 1;
            let old = islands_for(seed, 9);
            assert_eq!(old.len(), 2);
            for (i, m) in map.into_iter().enumerate() {
                assert_eq!(i, m.id);
                assert_eq!(near_for(seed, 10, m.o.x, m.o.z).unwrap().id, i);
                assert_eq!(m.o, islands_for(seed, 10)[i].o);
                for &neighbor in &map[..i] {
                    assert!(m.o.distance(neighbor.o) > m.extent() + neighbor.extent());
                    assert_ne!(m.form(), neighbor.form());
                }
                assert!(m.margin(0., 0.) > 79.99);
                narrow = narrow.min(m.extent());
                broad = broad.max(m.extent());
                for k in 0..9 {
                    for p in upland::trail(m, k) {
                        assert!(m.margin(p.x, p.z) > 6., "clipped trail {seed}/{i}");
                    }
                }
            }
            for m in old {
                assert_eq!(m.o, base(seed, m.id).o);
                assert_eq!(near_for(seed, 9, m.o.x, m.o.z).unwrap().id, m.id);
            }
            for (x, z) in [(0., 0.), (91., 51.), (215., 217.), (-76., 54.), (72., -64.)] {
                assert!(near_for(seed, 10, x, z).is_none());
            }
        }
        assert!(counts[1..].iter().all(|&n| n > 0));
        assert!(broad > narrow * 1.35);
    }
    #[test]
    fn stops_retain_their_group_and_island() {
        let spec = world::active();
        let n = per_island(spec.generator);
        for m in islands(spec.seed) {
            for k in 0..n {
                let i = stop(m.id, k);
                assert!(i < stops());
                assert_eq!(decode(i), (m.id, k));
            }
        }
    }
    #[test]
    fn seed_variants_keep_the_walk_and_channels_open() {
        for seed in (0..96).chain([693417, 405, 2036, u64::MAX]) {
            for m in islands(seed) {
                assert!(m.o.x.abs().max(m.o.z.abs()) + 80. < 256.);
                assert!(m.coast(0., 0.) < -4.);
                for i in 0..100 {
                    let t = i as f32 * 0.01;
                    let u = 12. + 48. * t;
                    for sign in [-1., 1.] {
                        let y = m.coast(u * sign, m.stream(u * sign));
                        assert!(y < -2.9, "seed {seed} u {u} floor {y}");
                        let height = m.coast(0., (26. + t * 16.) * sign);
                        assert!(height > 0.55);
                    }
                }
            }
        }
    }
    #[test]
    fn the_quay_and_tunnel_are_solid_from_both_sides() {
        let spec = world::active();
        if spec.generator < 6 {
            return;
        }
        for m in islands(spec.seed) {
            let u = 24.;
            let p = m.point(u, m.stream(u), 0.);
            let top = terrain::height(p.x, p.z);
            assert!(top > 2.5);
            assert!(terrain::safe(p.with_y(top + walking::EYE)));
            assert!(terrain::safe(p.with_y(-1.6)));
            assert!(!terrain::safe(p.with_y(top - 0.15)));
            let quay = m.point(0., 16., 4.12);
            assert!((terrain::height(quay.x, quay.z) - 2.5).abs() < 0.02);
            assert!(terrain::safe(quay));
            assert!(!terrain::safe(quay.with_y(2.22)));
            let stop = atoll::view(Camera::new(), m.id * 6);
            let mut c = stop;
            let mut vel = Vec3::ZERO;
            for _ in 0..120 {
                c.t += 1. / 60.;
                walking::advance(&mut c, Vec3::ZERO, 1. / 60., 0., &[], &mut vel);
            }
            assert!(
                c.eye.distance(stop.eye) < 0.002,
                "moving at rest {:?}",
                c.eye - stop.eye
            );
            let s = library::new(spec, "Lagoon".into(), stop);
            let pose = library::roundtrip(&s).unwrap().cam;
            assert!(pose.motion.foot && !pose.float);
            assert!(pose.eye.distance(stop.eye) < 0.001);
        }
    }
}
