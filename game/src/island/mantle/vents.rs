//! Ember hydrothermal fields. Score real wet faces in coherent fracture
//! belts. Only the mineral chimneys are solid. Plumes stay in the water.
use super::*;

const EMBER: usize = 3;
const VENT: u64 = 0x7665_6e74_7301;
const ROCK: f32 = 21.;
const SMOKE: f32 = 22.;
const SPARK: f32 = 23.;

struct Site {
    root: Vec3,
    normal: Vec3,
    grade: f32,
    seed: u64,
}

pub(super) struct Field {
    center: Vec3,
    seed: u32,
    rng: Rng,
    sites: Vec<Site>,
}

fn radial(angle: f32) -> Vec3 {
    vec3(angle.cos(), 0., angle.sin())
}

impl Field {
    pub(super) fn new(seed: u64, i: i32, j: i32) -> Self {
        Self {
            center: vec3(64. * i as f32 + 32., 0., 64. * j as f32 + 32.),
            seed: (seed ^ VENT) as u32,
            rng: Rng::new(world::key(seed, VENT, i, j, 0)),
            sites: Vec::new(),
        }
    }

    pub(super) fn sow(&mut self, [a, b, c]: [Vec3; 3], n: Vec3, area: f32) {
        if n.y < 0.53 || a.y.min(b.y).min(c.y) > -6.8 {
            return;
        }
        let g = &mut self.rng;
        for _ in 0..(area * 0.125 + g.f32()).min(12.) as usize {
            let p = a.lerp(b.lerp(c, g.f32()), g.f32().sqrt());
            if p.y > -6.8 {
                continue;
            }
            let env = habitat::sample(p + n * 0.48);
            if env.dominant() != EMBER {
                continue;
            }
            let tract = crate::island::ember::sample(world::active().seed, p);
            if tract.dormant > 0.065 || tract.region > 0.3 {
                continue;
            }
            let fault = vnoise2(0.043 * p.x + 0.014 * p.y, 0.056 * p.z, self.seed);
            let grade = 0.33 * fault
                + 0.29 * env.volcanic
                + 0.2 * env.weights[EMBER]
                + 0.11 * env.substrate
                + 0.09 * n.y
                + 0.22 * g.f32();
            self.sites.push(Site {
                root: p,
                normal: n,
                grade,
                seed: g.next_u64(),
            });
        }
    }

    pub(super) fn grow(
        mut self,
        m: &mut Mesh,
        flora: &Mesh,
        schools: &[clearance::Orbit],
        border: impl Fn(Vec3, f32) -> bool,
    ) {
        smoking_axis(m, self.center);
        if self.sites.is_empty() {
            return;
        }
        self.sites
            .sort_unstable_by(|a, b| b.grade.total_cmp(&a.grade));
        let budget = (2 + self.sites.len() / 67).min(11);
        let mut groups: Vec<(Vec3, f32)> = Vec::new();
        let mut occupied: Vec<_> = flora
            .blocks
            .iter()
            .chain(&flora.soft)
            .chain(&m.blocks)
            .chain(&m.soft)
            .copied()
            .filter(|&(_, r)| r > 0.095)
            .collect();
        let allowed = |p: Vec3, r: f32| {
            let d = p - self.center;
            let r = r + 0.08;
            d.x.abs().max(d.z.abs()) + r < 31.98
                && p.x.abs().max(p.z.abs()) + r < 998.
                && !border(p, r)
                && !schools.iter().any(|o| o.overlaps(p, r))
                && !clearance::reserved(p, r)
                && !super::super::discoveries::reserved(p, r)
                && !super::super::discoveries::bed_reserved(p, r)
                && clearance::resident_clear(p, r)
        };
        for site in self.sites {
            if groups.len() >= budget {
                break;
            }
            let p = site.root;
            if groups.iter().any(|&(q, r)| p.distance_squared(q) < r * r) {
                continue;
            }
            let mut rng = Rng::new(site.seed);
            let h = (rng.range(2.2, 5.65) + 0.72 * site.grade).min(-0.49 * p.y);
            let drift = radial(0.3 + 2.4 * vnoise2(p.x * 0.031, p.z * 0.031, self.seed));
            let downhill = vec3(site.normal.x, 0., site.normal.z);
            let view = if downhill.length_squared() > 0.022 {
                downhill.normalize()
            } else {
                -drift
            };
            let mut main = None;
            for size in [h, h * 0.71] {
                let stack = Stack::new(p, site.normal, size, &mut rng);
                if stack.fits(&occupied, &allowed) {
                    main = Some(stack);
                    break;
                }
            }
            let Some(stack) = main else {
                continue;
            };
            let h = stack.h;
            groups.push((p, rng.range(8.4, 15.6)));
            let tip = stack.at(1.);
            // A single unindexed marker per field for discovery and review.
            m.v(tip, view, Vec3::ZERO, 21.125, h);
            if std::env::var_os("MOONVEIL_VENT_LOG").is_some() {
                eprintln!("Vent {} {} {} {}", tip.x, tip.y, tip.z, h);
            }
            stack.deposit(m, &mut occupied, &mut rng, drift, true);
            // A shared fracture can have two mature throats. Look along both
            // sides of the seam for a peer before trying smaller offshoots.
            let seam = rng.range(0., TAU);
            let count = [1, 1, 2, 2, 3, 4][rng.below(6)];
            let mut made = 0;
            for j in 0..32 {
                if made >= count {
                    break;
                }
                let peer = made == 0 && j < 21;
                let angle =
                    seam + TAU * 0.5 * (j % 2) as f32 + (0.27 + 0.046 * j as f32) * rng.sym();
                let offset = if peer {
                    rng.range(0.59, 1.17)
                } else {
                    rng.range(0.46, 1.34)
                };
                let spot = p + radial(angle) * h * offset;
                let d = (spot - self.center).abs();
                if d.x.max(d.z) > 31.4 {
                    continue;
                }
                let (q, n) = terrain::bed_contact(spot.x, spot.z);
                if n.y < 0.5
                    || (q.y - p.y).abs() > 0.56 * h
                    || q.y > -4.
                    || habitat::sample(q + n * 0.4).dominant() != EMBER
                {
                    continue;
                }
                let size = if peer {
                    rng.range(0.78, 1.13)
                } else {
                    rng.range(0.26, 0.71)
                };
                let sub = Stack::new(q, n, (h * size).min(-0.59 * q.y), &mut rng);
                if sub.fits(&occupied, &allowed) {
                    sub.deposit(m, &mut occupied, &mut rng, drift, peer);
                    made += 1;
                }
            }
            if std::env::var_os("MOONVEIL_VENT_LOG").is_some() {
                eprintln!(
                    "Chimneys {} {} {} {} {}",
                    p.x,
                    p.y,
                    p.z,
                    made + 1,
                    stack.form
                );
            }
        }
    }
}

fn smoking_axis(m: &mut Mesh, tile: Vec3) {
    let seed = world::active().seed;
    for d in crate::island::ember::fields(seed) {
        let span = (d.chimney - tile).abs();
        if span.x.max(span.z) > 46. {
            continue;
        }
        let mut rng = Rng::new(world::mix(d.key ^ 0x6d6173736966));
        let side = Vec3::Y.cross(d.along);
        let drift = (side * rng.sym() + d.along * 0.52).normalize();
        let main = rng.range(8.7, 12.6);
        let mirror = if rng.chance(0.5) { -1. } else { 1. };
        let plan = [
            (0., 1.9, 1.),
            (5.1, 0.7, 0.8),
            (-5.3, 1.65, 0.74),
            (2.9, 6.5, 0.61),
            (-2.9, 7.6, 0.93),
            (6.35, -4.4, 0.45),
            (-6.15, -4.1, 0.49),
            (8.3, 4.9, 0.38),
            (-8.4, 5.2, 0.53),
            (5.4, -8., 0.31),
            (-5.3, -8.2, 0.28),
        ];
        // Stack dimensions and locations are sampled before testing ownership.
        // A plume on the opposite side of a tile seam gets the same current.
        for (k, &(x, z, scale)) in plan.iter().enumerate() {
            let mut g = Rng::new(world::mix(d.key ^ 0x737461636b ^ k as u64));
            if k > 3 && g.chance(0.23) {
                continue;
            }
            let spot =
                d.chimney + side * (mirror * x + g.sym() * 0.36) + d.along * (z + g.sym() * 0.61);
            let q = spot - tile;
            if !(-32. ..32.).contains(&q.x) || !(-32. ..32.).contains(&q.z) {
                continue;
            }
            let (p, n) = terrain::bed_contact(spot.x, spot.z);
            let h = (main * scale * g.range(0.87, 1.11)).min(-0.56 * p.y);
            let mut stack = Stack::new(p, n, h, &mut g);
            stack.radius = stack.radius.min(1.44 * scale);
            stack.axis = Vec3::Y * h + (stack.axis - Vec3::Y * h) * 0.66;
            if k == 0 {
                m.v(stack.at(1.), -d.along, Vec3::ZERO, 21.125, h);
            }
            if std::env::var_os("MOONVEIL_EMBER_LOG").is_some() {
                eprintln!("Smoker {k} foot {p:?} top {:?}", stack.at(1.));
            }
            stack.deposit(m, &mut vec![], &mut g, drift, k < 6);
            if k < 5 {
                let shoulder = if x > 0. { 1. } else { -1. };
                let branch = d.chimney
                    + side * (mirror * (x + 1.45 * scale * shoulder))
                    + d.along * (z - 0.84 * scale);
                let (q, up) = terrain::bed_contact(branch.x, branch.z);
                let mut spur = Stack::new(q, up, h * g.range(0.37, 0.70), &mut g);
                spur.radius *= 0.72;
                spur.axis += side * mirror * shoulder * 0.46;
                spur.deposit(m, &mut vec![], &mut g, drift, false);
            }
        }
    }
}

struct Stack {
    root: Vec3,
    axis: Vec3,
    bow: Vec3,
    h: f32,
    radius: f32,
    form: usize,
}

impl Stack {
    fn new(p: Vec3, n: Vec3, h: f32, g: &mut Rng) -> Self {
        let side = vec3(n.x, 0., n.z) * 0.16 + radial(g.range(0., TAU)) * 0.057;
        let form = g.below(3);
        Self {
            root: p,
            axis: (Vec3::Y + side) * h,
            bow: radial(g.range(0., TAU)) * h * g.range(0.008, 0.043),
            h,
            radius: h * [0.112, 0.149, 0.182][form] * g.range(0.96, 1.08),
            form,
        }
    }
    fn at(&self, t: f32) -> Vec3 {
        self.root + t * self.axis + self.bow * (4. * t * (1. - t))
    }

    // The flare meets the bed. The narrowing spheres follow the actual
    // incline of the stack, leaving space for swimmers above its throat.
    fn shell(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        [
            (0.055, 2.08),
            (0.194, 1.48),
            (0.337, 1.16),
            (0.469, 1.05),
            (0.592, 0.95),
            (0.71, 0.86),
            (0.816, 0.78),
            (0.905, 0.69),
            (0.974, 0.59),
        ]
        .into_iter()
        .map(|(t, k)| (self.at(t), self.radius * k))
    }
    fn fits(&self, occupied: &[(Vec3, f32)], allowed: &impl Fn(Vec3, f32) -> bool) -> bool {
        for &(q, r) in occupied {
            let t = ((q.y - self.root.y) / self.h).clamp(0.055, 0.974);
            let pad = self.radius * if t < 0.18 { 1.84 } else { 1.4 - 0.81 * t };
            if self.at(t).distance_squared(q) < (pad + r).powi(2) {
                return false;
            }
        }
        if !self.shell().all(|(p, r)| allowed(p, r)) {
            return false;
        }
        // Don't bridge open chasms or protrude under a neighbouring shelf.
        for j in 0..8 {
            let q = self.root + radial(TAU * j as f32 / 8.) * self.radius * 1.85;
            if (terrain::rock_top(q.x, q.z) - q.y).abs() > self.h * 0.36 {
                return false;
            }
        }
        terrain::sphere_clear(self.at(0.53), self.radius * 1.13)
            && terrain::sphere_clear(self.at(1.06), self.radius * 0.81)
    }

    fn deposit(
        &self,
        m: &mut Mesh,
        occupied: &mut Vec<(Vec3, f32)>,
        g: &mut Rng,
        drift: Vec3,
        main: bool,
    ) {
        for (p, r) in self.shell() {
            m.block(p, r);
            occupied.push((p, r));
        }
        let sides = if main { 30 } else { 18 };
        let spin = g.range(0., TAU);
        let warm = g.range(0.76, 1.);
        let pitch = g.range(-0.83, 0.83);
        let ash = [
            vec3(0.11, 0.134, 0.164),
            vec3(0.21, 0.146, 0.137),
            vec3(0.21, 0.204, 0.192),
        ][self.form]
            * g.range(0.88, 1.12);
        let rust = [
            vec3(0.31, 0.285, 0.316),
            vec3(0.58, 0.192, 0.095),
            vec3(0.51, 0.35, 0.17),
        ][self.form]
            * g.range(0.8, 1.17);
        let sulfur = [
            vec3(0.87, 0.551, 0.35),
            vec3(0.971, 0.461, 0.129),
            vec3(1., 0.848, 0.41),
        ][self.form];
        // From the foot, up through mineral shelves, back down inside the
        // chimney. The heat field is distinct from the sulphur deposits.
        // (axis fraction, radius, iron stain, liquid incandescence)
        let profile: &[(f32, f32, f32, f32)] = &[
            (0., 1.88, 0.32, 0.),
            (0.056, 1.68, 0.21, 0.),
            (0.122, 1.28, 0.5, 0.),
            (0.167, 1.13, 0.36, 0.),
            (0.221, 1.06, 0.16, 0.),
            (0.255, 1.15, 0.41, 0.),
            (0.278, 1.12, 0.49, 0.),
            (0.305, 0.84, 0.27, 0.),
            (0.38, 0.77, 0.22, 0.),
            (0.461, 0.81, 0.34, 0.),
            (0.534, 0.68, 0.16, 0.),
            (0.611, 0.64, 0.24, 0.),
            (0.659, 0.76, 0.55, 0.),
            (0.68, 0.76, 0.68, 0.),
            (0.701, 0.55, 0.28, 0.),
            (0.77, 0.57, 0.32, 0.),
            (0.834, 0.51, 0.53, 0.),
            (0.897, 0.406, 0.39, 0.),
            (0.938, 0.42, 0.74, 0.04),
            (0.965, 0.484, 0.82, 0.13),
            (0.988, 0.491, 0.96, 0.31),
            (1., 0.39, 1., 0.64),
            (0.997, 0.30, 0.59, 0.86),
            (0.974, 0.276, 0.18, 1.),
            (0.941, 0.254, 0.11, 1.),
        ];
        let mut points = Vec::with_capacity(profile.len() * sides);
        for (row, &(t, r, _, _)) in profile.iter().enumerate() {
            for col in 0..sides {
                let a = spin + TAU * col as f32 / sides as f32;
                let dir = radial(a + pitch * t);
                let flutes = 0.093 * (4. * a + 2.3 * t).sin()
                    + 0.081 * (7. * a - 3.5 * t).cos()
                    + 0.057 * (11. * a + 4.9 * t).sin()
                    + 0.038 * g.sym();
                let rockiness = (1. - ramp(0.83, 1., t) * 0.42) * (1. - ramp(0.1, 0.35, t) * 0.23);
                // Slender dark stacks have a pinched waist. Sulphur
                // terraces grow overlapping lips around a broad foot.
                let waist = ramp(0.18, 0.44, t) * (1. - ramp(0.78, 0.96, t));
                let shape = match self.form {
                    0 => 1. - 0.21 * waist,
                    1 => 1. + 0.09 * waist * (3. * a + 6. * t).cos(),
                    _ => 1. + waist * (0.135 * (31. * t - 0.72).cos() - 0.055),
                };
                let spoke = dir * self.radius * r * shape * (1. + flutes * rockiness);
                let ridge = self.h
                    * (0.013 * (3. * a + 8. * t).sin()
                        + 0.008 * (7. * a + 12. * t).cos()
                        + 0.002 * g.sym());
                let mut p = self.at(t) + spoke + Vec3::Y * ridge;
                // Shorten downhill lobes on steep faces. Simply draping an
                // unchanged radius can leave an apron well beyond the solid
                // foot of the stack. Keep the entire first row underground.
                if row < 5 {
                    let influence = 1. - ramp(0., 0.24, t);
                    let mut span = 1.;
                    for _ in 0..5 {
                        p = self.at(t) + spoke * span;
                        let ground = terrain::rock_top(p.x, p.z);
                        p.y +=
                            (ground - self.root.y - 0.058) * influence + ridge * (1. - influence);
                        let dist = (p - self.at(0.055)).length();
                        let limit = 2.05 * self.radius;
                        if dist < limit || p.distance(self.at(0.194)) < self.radius * 1.46 {
                            break;
                        }
                        span *= 0.96 * limit / dist;
                    }
                }
                points.push(p);
            }
        }
        let start = m.vtx.len() as u32;
        for (row, &(t, _, stain, melt)) in profile.iter().enumerate() {
            let lower = row.saturating_sub(1) * sides;
            let upper = (row + 1).min(profile.len() - 1) * sides;
            for col in 0..sides {
                let k = row * sides;
                let a = (col + 1) % sides;
                let b = (col + sides - 1) % sides;
                let p = points[k + col];
                let rise = points[upper + col] - points[lower + col];
                let around = points[k + a] - points[k + b];
                let n = rise.cross(around).normalize_or_zero();
                let weathered = ash.lerp(rust, stain).lerp(sulfur, ramp(0.62, 1., stain));
                let film = weathered * g.range(0.8, 1.13);
                let fissures = warm * (0.64 + 0.26 * (spin + 5. * t).sin() + 0.2 * t);
                m.v(p, n, film, ROCK, 0.6 + 0.36 * ramp(0., 0.25, t));
                m.motion([warm * melt, fissures, self.radius, 0.]);
                if row > 0 {
                    let v = start + (k + col) as u32;
                    let w = start + (k + a) as u32;
                    m.quad(v - sides as u32, v, w, w - sides as u32);
                }
            }
        }
        let pool = m.v(self.at(0.94), Vec3::Y, sulfur, ROCK, 0.84);
        m.motion([1., 0., self.radius, 0.]);
        for j in 0..sides {
            let ring = pool - sides as u32;
            m.tri(pool, ring + ((j + 1) % sides) as u32, ring + j as u32);
        }
        // Side accretions form broken pinnacles. Each starts inside the
        // central column and narrows within its collision envelope.
        let number = if main { 9 + g.below(6) } else { 4 + g.below(4) };
        for j in 0..number {
            let a = spin + 2.39996 * j as f32 + 0.27 * g.sym();
            let t = g.range(0.042, 0.63);
            let width = (1.15 - 0.92 * t) * self.radius;
            let foot = self.at(t) + radial(a) * width * 0.59;
            let reach = radial(a) * width * g.range(0.21, 0.38)
                + self.axis * g.range(0.09, 0.29) * (1. - 0.56 * t);
            let r = width * g.range(0.18, 0.34);
            let mut last = 0;
            for (u, s, shade) in [
                (0., 1., 0.23),
                (0.58, 0.9, 0.14),
                (0.84, 0.71, 0.55),
                (0.96, 0.64, 0.76),
                (1., 0.28, 0.48),
            ] {
                let row = m.vtx.len() as u32;
                for k in 0..8 {
                    let dir = radial(a + k as f32 * TAU / 8.);
                    let q = foot
                        + reach * u
                        + dir * r * s * g.range(0.83, 1.15)
                        + Vec3::Y * r * g.sym() * 0.14;
                    let color = ash.lerp(rust, shade).lerp(sulfur, ramp(0.52, 0.91, shade));
                    m.v(
                        q,
                        (dir + Vec3::Y * (1. - s)).normalize(),
                        color,
                        ROCK,
                        0.58 + u * 0.39,
                    );
                    m.motion([0., 0.27, self.radius, 0.]);
                    if u > 0. {
                        let next = (k + 1) % 8;
                        m.quad(last + k, row + k, row + next, last + next);
                    }
                }
                last = row;
            }
            for k in 1..7 {
                m.tri(last, last + k + 1, last + k);
            }
        }
        if main || g.chance(0.71) {
            self.vent(m, g, drift, main);
        }
    }

    fn vent(&self, m: &mut Mesh, g: &mut Rng, drift: Vec3, main: bool) {
        let source = self.at(0.966);
        let height = (self.h * g.range(0.76, 1.28)).min(-source.y - 0.81);
        if height < 0.52 {
            return;
        }
        let flow = drift * g.range(0.08, 0.23);
        // Ash is a continuous twisting, billowing surface. Its vertices
        // carry the stable phase along the plume and its radial direction.
        let rows = if main { 34 } else { 23 };
        let sides = if main { 14 } else { 10 };
        let width = self.radius * g.range(0.135, 0.212);
        m.jets.push(clearance::Jet {
            p: source,
            flow,
            height,
            width,
        });
        let phase = g.range(0., TAU);
        for j in 0..=rows {
            let u = j as f32 / rows as f32;
            let row = m.vtx.len() as u32;
            for k in 0..sides {
                let dir = radial(phase + TAU * k as f32 / sides as f32);
                m.v(source, dir, vec3(0.13, 0.14, 0.17), SMOKE, width);
                m.motion([flow.x, flow.z, height, u]);
                if j > 0 {
                    let next = (k + 1) % sides;
                    m.quad(row + k - sides, row + k, row + next, row + next - sides);
                }
            }
        }
        // Tiny incandescent grains escape on the margins of the jet.
        let count = if main { 37 } else { 13 };
        for j in 0..count {
            let offset = flow + radial(g.range(0., TAU)) * g.range(0.048, 0.27);
            let progress = (j as f32 + g.f32()) / count as f32;
            let reach = height * g.range(0.33, 0.93);
            let size = g.range(0.006, 0.026) * (0.85 + 0.5 * self.radius);
            let tint = vec3(1., g.range(0.42, 0.84), g.range(0.08, 0.23));
            let start = m.vtx.len() as u32;
            for n in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, Vec3::Y, -Vec3::Y] {
                m.v(source, n, tint, SPARK, size);
                m.motion([offset.x, offset.z, reach, progress]);
            }
            for k in 0..4 {
                let a = start + k;
                let b = start + (k + 1) % 4;
                m.tri(start + 4, b, a);
                m.tri(start + 5, a, b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chimney_forms_have_continuous_solid_shells_and_a_distinct_profile() {
        let mut rng = Rng::new(0x626173616c74);
        let mut forms = [false; 3];
        for _ in 0..96 {
            let h = rng.range(1., 6.6);
            let stack = Stack::new(Vec3::ZERO, vec3(0.73, 0.68, 0.).normalize(), h, &mut rng);
            forms[stack.form] = true;
            let size = stack.radius / stack.h;
            assert!([0.10..0.13, 0.14..0.17, 0.17..0.20][stack.form].contains(&size));
            let shell: Vec<_> = stack.shell().collect();
            assert!(shell
                .windows(2)
                .all(|w| w[0].0.distance(w[1].0) < w[0].1 + w[1].1));
            assert!(stack.at(0.5).distance(stack.at(1.) * 0.5) > 0.007 * h);
        }
        assert!(forms.into_iter().all(|v| v));
    }

    #[test]
    fn plume_uses_no_collision_and_stays_underwater() {
        let mut g = Rng::new(0x76656e74);
        for i in 0..48 {
            let depth = if i < 10 { 4.2 } else { g.range(6.8, 114.) };
            let p = vec3(g.sym() * 980., -depth, g.sym() * 980.);
            let h = g.range(1., 4.9).min(depth * 0.57);
            let column = Stack::new(p, Vec3::Y, h, &mut g);
            let mut mesh = Mesh::default();
            column.vent(&mut mesh, &mut g, Vec3::X, i % 2 == 0);
            assert!(mesh.blocks.is_empty() && mesh.soft.is_empty());
            for mat in [SMOKE, SPARK] {
                assert!(mesh.vtx.iter().any(|v| v.mat == mat));
            }
            for v in &mesh.vtx {
                assert!(Vec3::from(v.n).is_normalized());
                assert!((0.0..=1.).contains(&v.motion[3]));
                assert!(Vec3::from(v.p).y + v.motion[2] < -0.8);
            }
            for tri in mesh.idx.chunks_exact(3) {
                let material = mesh.vtx[tri[0] as usize].mat;
                assert!(tri.iter().all(|&k| mesh.vtx[k as usize].mat == material));
            }
        }
    }

    #[test]
    fn a_reserved_swim_lane_can_veto_the_crown_alone() {
        let mut g = Rng::new(1024);
        let stack = Stack::new(vec3(22., -40., 8.), Vec3::Y, 4.2, &mut g);
        let tip = stack.at(1.);
        assert!(!stack.fits(&[], &|p, r| p.distance(tip) > r));
        assert!(!stack.fits(&[(tip, 0.1)], &|_, _| true));
    }
}
