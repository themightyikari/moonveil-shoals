//! Ruined tidal sanctuaries cut below a cap of earth. Solid geometry for both
//! sides of the vault, undercrofts, stairs, lateral crawlways and the pier.
use super::*;
use crate::island::temples::{Plan, Site};
#[path = "cloister.rs"]
mod cloister;
const SLATE: Vec3 = Vec3::new(0.33, 0.38, 0.37);
const JADE: Vec3 = Vec3::new(0.12, 0.68, 0.59);
impl Field {
    pub(in crate::island::terrain) fn temple_complexes(&mut self) {
        for &s in self.necropolis.clone().iter() {
            let f = Court::new(s.o, s.front);
            let mut g = Rng::new(s.salt);
            let tint = [
                vec3(0.84, 0.75, 0.55),
                vec3(0.69, 0.63, 0.52),
                vec3(0.58, 0.71, 0.65),
            ][s.kind];
            let trim = [JADE, vec3(1., 0.53, 0.16), vec3(0.46, 0.85, 1.)][s.kind];
            let mark = self.v.len();
            self.earthen_cap(f, s);
            // Two terraces are joined by a narrower bridge. The cuts extend down
            // past the waterline, with a return stair on either side.
            for dir in [-1., 1.] {
                let span = if dir > 0. { 11. } else { 7. };
                let center = dir * (5.9 + span * 0.5);
                let width = if dir > 0. { 6.25 } else { 8.9 };
                self.course(
                    f.shift(0., -0.67, center),
                    vec3(width * 2., 1.13, span),
                    SLATE,
                    ROCK,
                );
                for row in 0..span as usize {
                    let z = dir * (6.4 + row as f32);
                    for block in 0..6 {
                        let x = (block as f32 - 2.5) * width / 3.;
                        let color = tint * g.range(0.7, 1.0);
                        self.course(
                            f.shift(x, -0.104, z),
                            vec3(width / 3. - 0.006, 0.208, 1.0),
                            color,
                            MARBLE,
                        );
                    }
                }
                for hand in [-1., 1.] {
                    for z in [6.8, 11.8] {
                        self.footing(f.shift(4.8 * hand, 0., dir * z), 2., 1.7, -0.95);
                    }
                }
            }
            // Wide flooded steps descend to the landing.
            for j in 0..20 {
                let z = 17.064 + 0.295 * j as f32;
                let top = -0.175 * (j + 1) as f32;
                self.course(
                    f.shift(0., top - 0.215, z),
                    vec3(5.35, 0.43, 0.328),
                    tint * g.range(0.67, 1.07),
                    MARBLE,
                );
            }
            for j in 0..32 {
                let z = -6.0 + (j as f32 + 0.5) * 0.375;
                let x = s.bridge(z);
                let width = 2.32 + 0.65 * (1. - z.abs() / 6.);
                self.course(
                    f.shift(x, -0.304, z),
                    vec3(width, 0.606, 0.396),
                    tint * g.range(0.69, 1.04),
                    MARBLE,
                );
                for q in [-1., 1.] {
                    let edge = f.shift(x + q * (width * 0.5 - 0.112), 0., z);
                    self.course(
                        edge,
                        vec3(0.15, 0.068, 0.36),
                        if j % 4 == 0 { trim } else { GOLD },
                        if j % 4 == 0 { LIGHT } else { BRONZE },
                    );
                    if j % 7 == 1 {
                        self.course(
                            edge.shift(0., 0.33, 0.),
                            vec3(0.25, 0.72, 0.32),
                            SLATE,
                            ROCK,
                        );
                        self.course(
                            edge.shift(0., 0.62, 0.),
                            vec3(0.26, 0.046, 0.34),
                            trim,
                            LIGHT,
                        );
                    }
                }
            }
            for q in [-1., 1.] {
                // Rubble surrounds two pierced walls. The dark entrance beside the
                // guardian is easy to miss. A small pool behind it opens into the cut.
                let secret = q == s.side;
                let corridor = if secret { 9.35 } else { 8.25 };
                let p = f.shift(q * corridor, 0., 0.);
                self.course(
                    p.shift(0., -0.4, -0.6),
                    vec3(2.34, 0.8, if secret { 19.4 } else { 13. }),
                    SLATE,
                    MARBLE,
                );
                self.course(
                    p.shift(0., -0.36, 8.77),
                    vec3(4.7, 0.72, 2.86),
                    tint,
                    MARBLE,
                );
                self.course(
                    f.shift(q * 7.13, -0.35, 8.64),
                    vec3(2.1, 0.7, 2.85),
                    tint,
                    MARBLE,
                );
                self.course(
                    f.shift(q * 8.56, -1.02, 11.75),
                    vec3(4.18, 2.02, 4.14),
                    SLATE,
                    52.,
                );
                for t in [1.4, 3.4, 5.4] {
                    self.course(
                        p.shift(q * 1.13, t, 0.2),
                        vec3(0.36, 0.16, 19.),
                        tint * 0.65,
                        52.,
                    );
                }
                let threshold = if secret { 6.2 } else { 4.1 };
                for i in 0..7 {
                    let h = i as f32;
                    self.course(
                        f.shift(q * 11.11, h - 0.49, -0.7),
                        vec3(1.17, 1.03, 24.),
                        SLATE * g.range(0.8, 1.27),
                        52.,
                    );
                    self.course(
                        f.shift(q * 6.8, h + 0.45, 0.),
                        vec3(0.86, 1., threshold * 2.),
                        tint * g.range(0.48, 0.74),
                        52.,
                    );
                    if !secret {
                        self.course(
                            f.shift(q * 8.3, h + 0.45, 4.85),
                            vec3(3.3, 1., 1.75),
                            SLATE,
                            ROCK,
                        );
                    }
                }
                if secret {
                    // The stair runs between the partition and the secret gallery.
                    // Swimmers can enter below the partition from the central pool.
                    for j in 0..24 {
                        let dz = -5.79 + j as f32 * 0.29;
                        self.course(
                            f.shift(q * 7.702, -0.18 * (j + 1) as f32 - 0.19, dz),
                            vec3(1.015, 0.38, 0.323),
                            tint,
                            MARBLE,
                        );
                    }
                    self.rose(
                        Court::new(p.at(1.12 * q, 1.96, -3.87), -f.x * q),
                        0.78,
                        10,
                        true,
                    );
                }
                for z in [-5.6, 0., 5.6] {
                    let tower = f.shift(5.4 * q, 0., z);
                    let depth = if z == 0. { s.nadir() - 3. } else { -10. };
                    self.course(
                        tower.shift(0., depth * 0.5, 0.),
                        vec3(1.5, -depth + 0.25, 1.62),
                        SLATE,
                        52.,
                    );
                    self.fluted(tower, tint, trim, &mut g);
                    if z == 0. && s.kind != 1 {
                        let x = 4.66 * q;
                        self.course(f.shift(x, -0.45, 0.), vec3(2.48, 0.9, 3.), tint, 52.);
                    }
                }
                if secret {
                    // Transverse lintels and wall niches break up the long return passage.
                    for k in 0..4 {
                        let z = k as f32 * 4.1 - 6.4;
                        for side in [-1., 1.] {
                            let rib = f.shift(q * (8.92 + side * 1.52), 1.78, z);
                            self.course(rib, vec3(0.4, 3.56, 0.54), tint * 0.74, MARBLE);
                            self.course(
                                rib.shift(0., 1.48, 0.),
                                vec3(0.72, 0.23, 0.81),
                                GOLD,
                                BRONZE,
                            );
                        }
                        self.course(
                            f.shift(q * 8.92, 3.56, z),
                            vec3(3.55, 0.42, 0.62),
                            SLATE,
                            MARBLE,
                        );
                        if k % 2 == 0 {
                            self.tidal_lamp(f.shift(q * 9.97, 2.21, z + 0.18), trim)
                        }
                    }
                }
                if s.kind == 2 {
                    for z in [-3.4, 0., 3.4] {
                        let pos = f.shift(q * 3.69, 5.83, z);
                        let fall = g.range(1.8, 3.9);
                        self.course(
                            pos.shift(0., -fall * 0.5 + 0.54, 0.),
                            vec3(0.057, fall + 1.12, 0.057),
                            GOLD,
                            BRONZE,
                        );
                        self.tidal_lamp(pos.shift(0., -fall, 0.), trim);
                    }
                }
                self.guardian(f.shift(q * 8.56, 0., 11.72), q, &mut g);
                self.course(
                    f.shift(q * 4.7, 0.54, 12.2),
                    vec3(1.36, 1.08, 1.36),
                    SLATE,
                    MARBLE,
                );
                self.course(
                    f.shift(q * 4.7, 1.07, 12.2),
                    vec3(1.52, 0.18, 1.53),
                    tint,
                    52.,
                );
                self.band(f.shift(q * 4.7, 0.78, 12.9), 1.28, 0.3, &mut g);
                for z in [7.4, -7.6] {
                    for y in 0..6 {
                        self.course(
                            f.shift(q * 4.68, y as f32 + 0.5, z),
                            vec3(3.86, 1.01, 1.36),
                            tint * g.range(0.67, 0.88),
                            52.,
                        );
                    }
                    let panel = f.shift(q * 4.82, 3.12, z + 0.73);
                    match s.kind {
                        0 => self.rose(panel, 1.11, 12, true),
                        1 => {
                            // Twin bronze calendars, one above the other.
                            for side in [-1., 1.] {
                                let spoke = panel.shift(q * side * 0.67, side * 0.69, 0.);
                                self.sun_disc(spoke, 0.76, 9);
                                self.rose(spoke.shift(0., 0., 0.12), 0.39, 8, true);
                            }
                        }
                        _ => {
                            for d in -1..=1 {
                                let k = d as f32;
                                let drop = 1.55 - 0.64 * k.abs();
                                let lamp = panel.shift(0.91 * k, 1.49, 0.165);
                                self.course(
                                    lamp.shift(0., -drop * 0.5, 0.),
                                    vec3(0.08, drop, 0.08),
                                    GOLD,
                                    BRONZE,
                                );
                                self.tidal_lamp(lamp.shift(0., -drop, 0.), trim);
                            }
                        }
                    }
                    self.band(panel.shift(0., 1.74, 0.), 3.63, 0.34, &mut g);
                }
                for z in [14.93, -10.14] {
                    let stump = f.shift(q * 4.83, 0., z);
                    let n = if z < 0. { 5 } else { 1 + g.below(4) };
                    for j in 0..n {
                        self.course(
                            stump.shift(0., 0.43 + 0.86 * j as f32, 0.),
                            vec3(1.21, 0.863, 1.26),
                            tint * 0.86,
                            MARBLE,
                        );
                    }
                    self.rubble(stump.shift(-q * 0.6, 0., 0.), &mut g, 5);
                }
            }
            for z in [7.4, -7.6] {
                let hub = f.shift(0., 2.28, z);
                for i in 0..19 {
                    let a = i as f32 * std::f32::consts::PI / 19.;
                    self.voussoir(
                        hub,
                        2.38,
                        3.14,
                        1.54,
                        a,
                        a + 0.163,
                        (if i % 4 == 1 { SLATE } else { tint }, MARBLE),
                    );
                    self.voussoir(
                        hub.shift(0., 0., 0.82),
                        2.8,
                        2.88,
                        0.12,
                        a,
                        a + 0.163,
                        (
                            if i % 3 == 1 { trim } else { GOLD },
                            if i % 3 == 1 { LIGHT } else { BRONZE },
                        ),
                    );
                }
                for q in [-1., 1.] {
                    self.course(
                        f.shift(q * 2.77, 1.14, z),
                        vec3(0.81, 2.29, 1.58),
                        tint,
                        52.,
                    );
                }
                self.course(f.shift(0., 5.82, z), vec3(12.6, 0.92, 1.75), SLATE, 52.);
                self.band(f.shift(0., 5.82, z + 0.9), 11.5, 0.4, &mut g);
            }
            for i in 0..8 {
                // Leave twin archways behind the altar. End piers sit
                // outside both routes back to the old sanctuary.
                for (x, width) in [
                    (0., 3.04),
                    (-3.04, 3.04),
                    (3.04, 3.04),
                    (-5.24, 1.37),
                    (5.24, 1.37),
                    (-10.05, 1.63),
                    (10.05, 1.63),
                ] {
                    self.course(
                        f.shift(x, i as f32 - 0.65, -12.21),
                        vec3(width + 0.01, 1., 1.42),
                        SLATE * g.range(0.73, 1.29),
                        52.,
                    );
                }
            }
            let altar = f.shift(0., 0., -11.23);
            self.rose(altar.shift(0., 3.06, 0.08), 2.0, 14 + s.kind * 3, true);
            self.sun_disc(altar.shift(0., 3.06, 0.27), 0.88, 10);
            for i in 0..4 {
                self.course(
                    altar.shift(0., 0.17 + 0.34 * i as f32, 0.62),
                    vec3(5. - i as f32 * 0.56, 0.34, 1.87 - i as f32 * 0.18),
                    tint,
                    MARBLE,
                );
            }
            self.cloister(f, s, tint, trim);
            eprintln!(
                "Temple {} at {:?}, {} vertices, door {:?}",
                s.name(),
                s.o,
                self.v.len() - mark,
                s.at(0., 1.62, 15.15)
            );
        }
    }
    fn tidal_lamp(&mut self, f: Court, trim: Vec3) {
        self.course(f, vec3(0.39, 0.67, 0.39), trim, LIGHT);
        for x in [-0.2, 0.2] {
            for z in [-0.2, 0.2] {
                self.course(f.shift(x, 0., z), vec3(0.053, 0.74, 0.053), PATINA, BRONZE);
            }
        }
        for hand in [-1., 1.] {
            for k in 0..3 {
                let t = k as f32;
                let w = 0.59 - t * 0.145;
                self.course(
                    f.shift(0., hand * (0.365 + t * 0.083), 0.),
                    vec3(w, 0.09, w),
                    if k == 1 { GOLD } else { PATINA },
                    BRONZE,
                );
            }
        }
    }
    fn fluted(&mut self, f: Court, c: Vec3, trim: Vec3, g: &mut Rng) {
        for (y, w, h) in [
            (0.24, 1.81, 0.48),
            (0.56, 1.54, 0.16),
            (5.78, 1.52, 0.22),
            (6.12, 1.85, 0.53),
        ] {
            self.course(f.shift(0., y, 0.), vec3(w, h, w), c, 52.);
        }
        for j in 0..6 {
            let y = 0.65 + j as f32 * 0.84;
            let w = 1.29 - 0.037 * j as f32;
            self.course(
                f.shift(0., y + 0.41, 0.),
                vec3(w, 0.84, w),
                c * g.range(0.48, 0.87),
                52.,
            );
            self.course(
                f.shift(0., y, 0.),
                vec3(w + 0.064, 0.09, w + 0.064),
                if j == 4 { trim } else { GOLD },
                if j == 4 { LIGHT } else { 61. },
            );
            for dx in [-0.24, 0., 0.24] {
                self.course(
                    f.shift(dx, y + 0.42, w * 0.5),
                    vec3(0.14, 0.66, 0.107),
                    c,
                    52.,
                );
            }
        }
    }
    // Vault soffit, mossy crown, outside cliffs and light shaft all share
    // edges. Faces at the breach return from the upper surface to the soffit.
    fn earthen_cap(&mut self, f: Court, s: Site) {
        let base = self.v.len() as u32;
        let plan = s.plan();
        let (w, d) = (100u32, 120u32);
        let stride = w + 1;
        let size = (w + 1) * (d + 1);
        let variant = s.kind as f32;
        for outside in [true, false] {
            for j in 0..=d {
                for i in 0..=w {
                    let x = (i as f32 - 50.) * 0.5;
                    let z = (j as f32 - 98.) * 0.5;
                    let grit =
                        noise(x, z, 2.16, s.salt as u32) + 0.49 * noise(x, z, 0.74, s.salt as u32);
                    let annex = ramp(-9.7, -13.35, z);
                    let side = lerp(
                        ramp(10.6, 14.8, x.abs()),
                        ramp(21.45, 24.98, x.abs()),
                        annex,
                    )
                    .max(ramp(-45., -48.85, z));
                    let wave = 0.86 * (x * 0.79 + z * 0.2).sin() + 0.7 * (z * 0.53 - variant).cos();
                    let rim = ramp(6., 11., z);
                    let dome = ramp(10., 1., x.hypot(z - plan.hall));
                    let vault =
                        annex * (2.46 + 1.24 * ramp(-11., 11., x * plan.hand)) + 1.88 * dome;
                    let low = 6.67 + 0.27 * wave + grit * 0.65 - 0.92 * rim + vault;
                    let crown = 10.6
                        + 2.3 * (x * 0.22 + variant).cos()
                        + 1.1 * wave
                        + 1.5 * grit
                        + vault * 0.78;
                    let y = if outside {
                        lerp(crown.max(low + 1.63), -4.9, side)
                    } else {
                        lerp(low, -6.8, side)
                    };
                    let ox = x + side * (x * 0.47 + z).sin() * 0.58;
                    let oz = z + rim * (wave + 0.54 * grit) - 3.1 * rim * (1. - side);
                    let earth = outside && side < 0.47 && rim < 0.83;
                    let c = if earth {
                        vec3(0.36, 0.47, 0.22)
                    } else {
                        vec3(0.33, 0.36, 0.3)
                    };
                    self.push(
                        f.at(ox, y, oz),
                        c * (0.91 + grit * 0.18),
                        if earth { GRASS } else { ROCK },
                        if outside { 0.91 } else { 0.63 },
                    );
                }
            }
        }
        let hole = |i: i32, j: i32| {
            let x = (i as f32 + 0.5 - 50.) * 0.5;
            let z = (j as f32 + 0.5 - 98.) * 0.5;
            i < 0
                || i >= w as i32
                || j < 0
                || j >= d as i32
                || ((x - variant * 0.56 * s.side).hypot(z * 1.08) < 1.62 + 0.49 * variant)
                || x.hypot((z - plan.hall) * 1.05) < 2.83 + 0.18 * variant
                || (x - plan.hand * plan.wide).hypot((z - plan.hall) * 0.59) < 1.8
                || (x + plan.hand * plan.narrow).hypot((z - plan.hall - 1.55) * 1.2) < 1.18
                || (x.abs() - 2.35).hypot((z - plan.choir) * 0.86) < 1.04
        };
        for i in 0..w as i32 {
            for j in 0..d as i32 {
                if hole(i, j) {
                    continue;
                }
                let a = base + stride * j as u32 + i as u32;
                let b = a + stride;
                let l = size;
                self.quad(a, b, b + 1, a + 1);
                self.quad(a + l, a + 1 + l, b + 1 + l, b + l);
                for (dx, dz, e, t) in [
                    (-1, 0, a, b),
                    (0, 1, b, b + 1),
                    (1, 0, b + 1, a + 1),
                    (0, -1, a + 1, a),
                ] {
                    if hole(i + dx, j + dz) {
                        self.quad(t, e, e + l, t + l);
                    }
                }
            }
        }
        self.finish(base);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated_sanctuary_is_sealed_and_the_seven_stairs_reach_their_landings() {
        // An isolated, off-axis site catches a local run interpreted in
        // world coordinates even when its flat approach happens to be clear.
        let site = Site {
            o: vec3(-84., 2.24, 106.),
            front: vec3(-0.8, 0., -0.6),
            side: -1.,
            salt: key(405, 0x736872696e65, 0, 0, 0),
            kind: 0,
        };
        let mut field = Field {
            boroughs:Vec::new(),
            ramparts:None,
            geo: Geology::new(405, 11, 1),
            digest: std::sync::OnceLock::new(),
            edits: std::sync::OnceLock::new(),
            quarry: Vec::new(),
            open_walls: 0..0,
            drip_roots: Vec::new(),
            v: Vec::new(),
            t: Vec::new(),
            bins: vec![vec![]; N * N],
            tops: vec![f32::NEG_INFINITY; N * N],
            shelf_vertices: 4,
            ground_end: 2,
            rock_start: 0,
            necropolis: vec![site].into(),
            littoral: Default::default(),
        };
        for (x, z) in [(-55., -55.), (-55., 55.), (55., 55.), (55., -55.)] {
            field.push(site.at(x, -14., z), SLATE, ROCK, 1.);
        }
        field.quad(0, 1, 2, 3);
        field.finish(0);
        field.temple_complexes();
        field.rock_start = field.t.len() as u32;
        // The winding-based interior test needs a matching opposite
        // edge on every side, including the holes in the earthen ceiling.
        let mut edges = Vec::with_capacity(3 * field.t.len());
        for &[a, b, c] in &field.t[2..] {
            for (u, v) in [(a, b), (b, c), (c, a)] {
                edges.push((u.min(v), u.max(v), u < v));
            }
        }
        edges.sort_unstable();
        for pair in edges.chunks(2) {
            let (a, b, d) = pair[0];
            assert!(!d);
            assert_eq!(pair[1], (a, b, true));
        }
        let plan = site.plan();
        let mut flights = vec![plan.spine()];
        for q in [-1., 1.] {
            for z in [Plan::FOYER, plan.hall, plan.choir] {
                flights.push(plan.stair(q, z))
            }
        }
        for (a, b) in flights {
            let risers = ((a.y - b.y).abs() / 0.16).round() as usize;
            for j in 0..risers {
                let t = (j as f32 + 0.5) / risers as f32;
                let at = a.lerp(b, t);
                let p = site.at(at.x, at.y, at.z);
                let bin_id = bin(p.z) * N + bin(p.x);
                assert!(
                    field.bins[bin_id].iter().any(|&i| {
                        let [a, b, c] = field.xyz(i);
                        (b - a).cross(c - a).y > 0.
                            && nearest(p, a, b, c).distance_squared(p) < 0.0001
                    }),
                    "missing tread at {at:?}"
                );
                assert!(
                    field.safe(p + Y * 1.62),
                    "low ceiling or open shell at {at:?}"
                );
            }
        }
    }
}
