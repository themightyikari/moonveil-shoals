//! Reserve buildable terraces in the terrain itself, before plants and paths.
//! Version 13 sizes each terrace to the planned streets and farm apron.
//! Version 14 keeps the original contours along the castle walls.
use super::*;
#[derive(Clone, Copy, Debug)]
pub(in crate::island) struct District {
    pub p: Vec3,
    pub rx: f32,
    pub rz: f32,
    pub turn: u8,
    pub kind: usize,
    pub island: usize,
}
impl District {
    pub fn distance(self, p: Vec3) -> f32 {
        let q = (p - self.p).abs();
        (q.x - self.rx).max(q.z - self.rz)
    }
}
pub(in crate::island) fn districts() -> Vec<District> {
    field().boroughs.clone()
}
pub(super) fn graded(
    p: Vec3,
    towns: &[District],
    sites: &[super::super::temples::Site],
    protected: &[Vec3],
    ramparts: Option<&ramparts::Apron>,
) -> f32 {
    let mut y = p.y;
    let mut weight = 0.;
    for d in towns {
        let distance = d.distance(p);
        if distance > 24. {
            continue;
        }
        let modern = d.rx.max(d.rz) > [34., 19., 21.][d.kind];
        let mut width = (6. + (p.y - d.p.y).abs() * 0.85).min(14.);
        let mut distance = distance;
        let mut level = d.p.y;
        if let Some(apron) = ramparts.filter(|_| d.kind == 0) {
            (distance, level, width) = apron.grade(*d, p);
        } else if modern && distance > 0. {
            // Round the corners of the embankment beyond the last foundations.
            // Let rocky spurs and sand tongues extend at different distances.
            let q = (p - d.p).abs();
            let dx = (q.x - d.rx).max(0.);
            let dz = (q.z - d.rz).max(0.);
            distance = dx.hypot(dz);
            let ripple =
                (p.x * 0.19 + p.z * 0.12).sin() * 2.8 + (p.x * 0.39 - p.z * 0.28).cos() * 1.45;
            width = (width + 2.1 + ripple + 4.8 * ramp(1., -1., p.y)).clamp(5., 23.);
        }
        let mut influence = 1. - ramp(0.1, width, distance);
        if modern && distance > 0. && influence > 0. {
            influence *= ramp(256., 251., p.x.abs().max(p.z.abs()));
            // Leave the floor and roof of the adjacent cave in their original
            // relationship. A side passage may run under the terrace apron.
            let nearest = protected
                .iter()
                .map(|&q| (q - p).with_y(0.).length_squared())
                .fold(100., f32::min);
            influence *= ramp(6.5, 9.4, nearest.sqrt());
        }
        if influence < 0.001 {
            continue;
        }
        if distance > 0. && sites.iter().any(|s| s.guard_radius(p, 0.9)) {
            continue;
        }
        let relief = 0.024 * (p.x * 0.9).sin() * (p.z * 0.68).cos();
        let target = lerp(p.y, level + relief, influence);
        if ramparts.is_none() {
            // Existing saves keep their original district order.
            y = target;
        } else if influence >= 1. {
            // A neighbouring slope must never replace a foundation.
            return target;
        } else {
            // Aprons can extend 23 m into an 11 m gap. Weight each slope
            // continuously from zero at its toe to full priority at its rim.
            let w = influence / (1. - influence);
            y = if weight == 0. {
                target
            } else {
                lerp(y, target, w / (weight + w))
            };
            weight += w;
        }
    }
    y
}
impl Field {
    pub(super) fn prepare_districts(&mut self) {
        let protected = super::super::caverns::reservation(self.geo.seed, self.geo.generator);
        let mut options = vec![];
        for isle in atoll::islands_for(self.geo.seed, self.geo.generator) {
            let r = isle.extent().floor() as i32;
            for dx in (-r..r).step_by(4) {
                for dz in (-r..r).step_by(4) {
                    let c = isle.o + vec3(dx as f32, 0., dz as f32);
                    if c.abs().max_element() > 222. {
                        continue;
                    }
                    let y = self.sample(c.x, c.z, self.ground_end);
                    if !((if self.geo.generator >= 13 { -6. } else { 0.8 })..38.).contains(&y) {
                        continue;
                    }
                    options.push((isle.id, c.with_y(y)));
                }
            }
        }
        for (kind, rx, rz) in [(0, 33.7, 33.7), (1, 19., 19.), (2, 17., 21.)] {
            let modern = self.geo.generator >= 13;
            let (rx, rz) = if modern {
                let size = super::super::borough::shape(self.geo.seed, kind).extent;
                // A curtain can step out by 6.4 m. Reserve its full depth,
                // including a footing and the last row of supporting vertices.
                let pad = if self.geo.generator >= 14 && kind == 0 {
                    4.
                } else {
                    0.
                };
                (size.x + pad, size.y + pad)
            } else {
                (rx, rz)
            };
            let mut best: Option<(f32, District)> = None;
            for &(island, p) in &options {
                let hash = key(
                    self.geo.seed,
                    0xda11da1,
                    p.x as i32,
                    p.z as i32,
                    kind as u64,
                );
                let turn = (hash % 4) as u8;
                let (rx, rz) = if turn % 2 == 1 { (rz, rx) } else { (rx, rz) };
                let mut d = District {
                    p,
                    rx,
                    rz,
                    turn,
                    kind,
                    island,
                };
                if (modern && d.distance(super::lagoon::CENTRE) < 40.)
                    || protected.iter().any(|&q| d.distance(q) < 9.5)
                    || p.x.abs() + rx > 251.
                    || p.z.abs() + rz > 251.
                    || self
                        .boroughs
                        .iter()
                        .any(|other| other.distance(p) < rx.max(rz) + 11.)
                {
                    continue;
                }
                let mut samples = [0.; 49];
                let mut penalty = if modern && p.y < 0.8 {
                    180. + (0.8 - p.y) * 55.
                } else {
                    0.
                };
                let mut n = 0;
                let mut high = 0f32;
                let mut low = 999f32;
                for j in -3..=3 {
                    for i in -3..=3 {
                        let q =
                            p + vec3((rx - 0.4) * i as f32 / 3., 0., (rz - 0.4) * j as f32 / 3.);
                        let h = self.sample(q.x, q.z, self.ground_end);
                        if h < 0.4 {
                            penalty += if modern {
                                2.95 + (-h).max(0.) * 0.86
                            } else {
                                1.25 + (-h).max(0.) * 0.42
                            };
                        }
                        if self.necropolis.iter().any(|s| s.guard_radius(q, 6.)) {
                            penalty += 150.;
                        }
                        if self
                            .intersection(q.x, q.z, self.ground_end, self.t.len() as u32, -1.)
                            .is_some()
                        {
                            penalty += 30.;
                        }
                        high = high.max(h);
                        low = low.min(h);
                        samples[n] = h;
                        n += 1;
                    }
                }
                samples.sort_by(f32::total_cmp);
                let grade = samples[24].clamp(1.35, 28.);
                let cut = samples.iter().map(|v| (v - grade).abs()).sum::<f32>() / 49.;
                let taken = self.boroughs.iter().filter(|s| s.island == island).count();
                let score = penalty
                    + cut * 4.0
                    + (high - low) * 0.65
                    + if kind == 2 { grade * 0.6 } else { 0. }
                    + taken as f32 * 15.
                    + ((hash >> 9) % 500) as f32 * 0.003;
                d.p.y = grade;
                if best.is_none_or(|(v, _)| score < v) {
                    best = Some((score, d))
                }
            }
            let Some((cost, mut d)) = best else { continue };
            if kind == 0 || (self.geo.generator >= 13 && kind == 1) {
                // For the same square foundation choose the gate that leads
                // onto traversable ground rather than into a bluff or the surf.
                let approach = |r: u8| {
                    let f = [Vec3::Z, Vec3::X, -Vec3::Z, -Vec3::X][r as usize];
                    let side = Vec3::Y.cross(f);
                    let mut score = 0.;
                    let reach = if r % 2 == 0 { d.rz } else { d.rx };
                    for x in [-4., 0., 4.] {
                        let mut h = d.p.y;
                        for k in 0..10 {
                            let q = d.p
                                + f * ((if modern { reach + 1.3 } else { 35. }) + k as f32 * 1.9)
                                + side * (x + if kind == 1 { 6. } else { 0. });
                            let y = self.sample(q.x, q.z, self.ground_end);
                            // Prefer dry, gradual land outside the port up to the
                            // last few metres. A deep fairway beyond is useful.
                            if kind == 1 && k >= 6 {
                                score += (y + 1.9).max(0.) * 1.7;
                                continue;
                            }
                            score += (y - h).abs() * 1.6 + (y - d.p.y).abs() * 0.34;
                            if y < 0.6 {
                                score += 4.
                            }
                            h = y;
                        }
                    }
                    score
                };
                let turn = (0..4)
                    .filter(|&r| !modern || r % 2 == d.turn % 2)
                    .min_by(|&a, &b| approach(a).total_cmp(&approach(b)))
                    .unwrap();
                d.turn = turn
            }
            eprintln!("Settlement terrace {d:?} grade score {cost:.2}");
            self.boroughs.push(d);
        }
        if self.boroughs.is_empty() {
            return;
        }
        // Read the unmodified shelf once. The layout and chart both reuse
        // these heights even after grading, excavation or player edits.
        if self.geo.generator >= 14 {
            if let Some(&d) = self.boroughs.iter().find(|d| d.kind == 0) {
                self.ramparts = Some(Arc::new(ramparts::Apron::survey(self, d)));
            }
        }
        // Blend back into original hills over a cut-dependent apron. Leave
        // crypt roofs and natural cave mouths outside the built precinct.
        for i in 0..self.shelf_vertices {
            let p = self.v[i].p;
            self.v[i].p.y = graded(
                p,
                &self.boroughs,
                &self.necropolis,
                &protected,
                self.ramparts.as_deref(),
            );
        }
        for v in &mut self.v[..self.shelf_vertices] {
            v.n = Vec3::ZERO
        }
        for &[i, j, k] in &self.t[..self.ground_end as usize] {
            let [a, b, c] = [i, j, k].map(|t| self.v[t as usize].p);
            let normal = (b - a).cross(c - a).normalize_or_zero();
            for t in [i, j, k] {
                self.v[t as usize].n += normal;
            }
        }
        for v in &mut self.v[..self.shelf_vertices] {
            v.n = v.n.normalize_or(Vec3::Y)
        }
        for (i, ids) in self.bins.iter().enumerate() {
            if ids.is_empty() {
                continue;
            }
            self.tops[i] = ids
                .iter()
                .map(|&id| {
                    self.t[id as usize]
                        .iter()
                        .map(|&v| self.v[v as usize].p.y)
                        .fold(f32::NEG_INFINITY, f32::max)
                })
                .fold(f32::NEG_INFINITY, f32::max);
        }
    }
}
