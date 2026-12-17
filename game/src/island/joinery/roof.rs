use super::*;

impl Yard<'_> {
    pub(super) fn roof(&mut self, t: usize, steep: bool) {
        // Both kits meet on exact half-bay dimensions. The name "26" refers
        // to a 1:2 pitch and all courses are measured from the same eave.
        let rise = if steep { 1.6 } else { 0.8 };
        let slope = rise / BAY;
        let peak = rise + 0.082;
        let f = match t {
            0 => REED,
            2 => BRICK,
            3 => SLATE,
            4 => COPPER,
            _ => TEAK,
        };
        if t == 9 {
            self.gable(rise);
            return;
        }
        if t == 5 {
            self.round_hip(rise);
            return;
        }
        if matches!(t, 6..=7) {
            self.hip(t, peak, slope);
            return;
        }
        let n = if steep { 8 } else { 6 };
        let half = t == 8;
        for sign in [-1., 1.] {
            if half && sign < 0. {
                continue;
            }
            let at =
                |x: f32, z: f32| vec3(sign * x - if half { 0.8 } else { 0. }, peak - x * slope, z);
            for z in [-1.538, -0.768, 0.768, 1.538] {
                // Keep the upper edge below the shingle bed even at 45°.
                self.stock(
                    at(0., z) - Y * 0.028,
                    at(1.56, z) - Y * 0.028,
                    Y * 0.051,
                    Z * 0.056,
                    0.011,
                    OAK,
                );
            }
            self.rail_for_roof(
                at(1.527, -BAY + 0.012).with_y(0.069),
                at(1.527, BAY - 0.012).with_y(0.069),
                OAK,
            );
            // Roof boards remain visible from below. Shingles sit above
            // the boards with a raised lower lip shadowing the next course.
            self.prism(
                [at(0., -BAY), at(0., BAY), at(BAY, BAY), at(BAY, -BAY)],
                Y * 0.038,
                OAK,
            );
            let cols = match t {
                0 => 12,
                2 => 11,
                3 => 7,
                4 => 6,
                _ => 8,
            };
            let spacing = 3.2 / cols as f32;
            let rows = if t == 4 { 1 } else { n };
            for j in 0..rows {
                let x0 = BAY * j as f32 / rows as f32;
                let x1 = BAY * (j + 1) as f32 / rows as f32;
                let off = if j % 2 == 0 && t != 2 { 0.5 } else { 0. };
                for i in 0..=cols {
                    let u = -BAY + (i as f32 - off) * spacing;
                    let z0 = u.max(-BAY) + 0.003;
                    let z1 = (u + spacing).min(BAY) - 0.003;
                    if z1 <= z0 + 0.021 {
                        continue;
                    }
                    let lip = if t == 4 {
                        0.038
                    } else {
                        0.061 + self.rand() * 0.026
                    };
                    // Recess the high end of each shingle flush into the
                    // backing board. Only the four exposed faces are drawn.
                    let z = if sign > 0. { z1 } else { z0 };
                    let span = Z * (sign * (z0 - z1));
                    let a = at(x0, z) + Y * 0.038;
                    let b = at(x1, z) + Y * (lip + 0.034);
                    let heel = at(x1, z) + Y * 0.038;
                    let tone = f.lit(0.89 + 0.21 * self.rand());
                    self.panel([a, b, b + span, a + span], tone);
                    self.panel([b, heel, heel + span, b + span], tone.lit(0.81));
                    self.face([a, heel, b], tone, X, z);
                    self.face([a + span, b + span, heel + span], tone, X, z);
                    if t == 2 || t == 4 {
                        let r = if t == 2 { 0.0245 } else { 0.0105 };
                        // Turned edges stay inside the shingle. The old
                        // return shared both side and lip planes with it.
                        let offset = Y * 0.003 - Z * (sign * (r + 0.007));
                        let inset = (b - a).normalize() * 0.008;
                        self.stock(
                            a + offset + inset,
                            b + offset - inset,
                            Y * r,
                            Z * r,
                            0.,
                            f.lit(1.13),
                        )
                    }
                }
            }
        }
        self.truss(rise, half);
        if !half {
            let cap = if t == 1 { OAK } else { f.lit(1.13) };
            for i in 0..8 {
                let z = (i as f32 - 4.) * 0.4;
                self.stock(
                    vec3(0., peak + 0.043, z.max(-BAY + 0.009)),
                    vec3(0., peak + 0.043, (z + 0.399).min(BAY - 0.009)),
                    Y * 0.073,
                    X * 0.099,
                    0.047,
                    cap,
                )
            }
        }
    }
    // The centre pair of rafters, tie and upright form two open
    // right triangles. The lean roof gets just the high-side post.
    fn truss(&mut self, rise: f32, half: bool) {
        let ridge = if half { -0.8 } else { 0. };
        let width = if half { 0.8 } else { BAY };
        let post = if half { -0.732 } else { 0. };
        let top = rise + 0.032 - (post - ridge) * rise / BAY;
        // Let the eave rails own the underside where the tie meets them.
        self.rail(-width + 0.007, width - 0.007, 0.064, 0., 0.116, 0.147, ASH);
        self.post(post, 0., 0.014, top, 0.132, 0.161, ASH);
        self.inlay(
            vec3(post, 0.145, 0.),
            vec3(post, top - 0.063, 0.),
            0.083,
            if rise > 1. { 3 } else { 2 },
        );
        for side in [-1., 1.] {
            if half && side < 0. {
                continue;
            }
            let at = |run: f32| vec3(ridge + side * run, rise + 0.036 - run * rise / BAY, 0.);
            self.stock(at(0.), at(1.536), Y * 0.067, Z * 0.068, 0.012, ASH);
            self.inlay(at(0.17), at(1.285), 0.071, 2);
            for z in [-0.074, 0.074] {
                self.rivet(vec3(ridge + side * 1.486, 0.064, z), 0.024, PINE);
            }
        }
    }

    fn gable(&mut self, rise: f32) {
        let pitch = rise / BAY;
        // Scribe both ends of every board to the underside of the roof.
        // The final short course disappears behind the king post.
        let rows = if rise > 1. { 9 } else { 5 };
        let span = |y: f32| BAY - y / pitch;
        for i in 0..rows {
            let lo = (rise * i as f32 / rows as f32).max(0.008);
            let hi = (rise * (i + 1) as f32 / rows as f32).min(rise - 0.014);
            let (l, r) = (span(lo), span(hi));
            let d = if i % 2 == 0 { 0.041 } else { 0.037 };
            self.prism(
                [
                    vec3(-l, lo, -d),
                    vec3(l, lo, -d),
                    vec3(r, hi, -d),
                    vec3(-r, hi, -d),
                ],
                Z * (d * 2.),
                PINE.lit(if i % 2 == 0 { 0.95 } else { 0.83 }),
            );
        }
        self.rail(-BAY, BAY, 0.064, 0., 0.128, 0.188, ASH);
        self.post(0., 0., 0.008, rise + 0.032, 0.155, 0.211, ASH);
        self.inlay(Y * 0.155, Y * (rise - 0.086), 0.109, rows / 2);
        for side in [-1., 1.] {
            let chord = |x: f32| vec3(x * side, rise - 0.057 - x * pitch, 0.);
            self.stock(
                chord(0.),
                chord(span(0.129)),
                Y * 0.068,
                Z * 0.086,
                0.014,
                ASH,
            );
            self.inlay(
                vec3(side * 0.101, 0.064, 0.),
                vec3(side * 1.481, 0.064, 0.),
                0.097,
                3,
            );
            // Opposite diagonals occupy separate depths at the crossing.
            for face in [-1., 1.] {
                for (x, y, z) in [(0.068, 0.78, 0.076), (0.745, 0.116, 0.051)] {
                    let a = vec3(x * side, 0.105, face * z);
                    let b = chord(y).with_z(face * z);
                    let wide = (b - a).normalize().cross(Z) * 0.037;
                    self.stock(a, b, wide, Z * 0.016, 0.005, OAK);
                }
            }
            self.rivet(vec3(0., 0.066, side * 0.106), 0.026, PINE);
        }
    }

    fn rail_for_roof(&mut self, a: Vec3, b: Vec3, f: Finish) {
        self.stock(a, b, X * 0.072, Y * 0.069, 0.011, f)
    }
    // Keep the outer eave on a square 3.2 m player bay. The transition
    // course carries a circular metal cap with the source's radial seams.
    fn round_hip(&mut self, rise: f32) {
        let steep = rise > 1.;
        let (count, bearing) = super::super::borough::round_course(if steep { 519 } else { 509 });
        let axis = |i: usize| {
            let (s, c) = (bearing + TAU * (i % count) as f32 / count as f32).sin_cos();
            vec3(c, 0., s)
        };
        let course = |i: usize, k: usize| {
            let ray = axis(i);
            let (r, h) = match k {
                0 => (BAY / ray.abs().max_element(), 0.),
                1 => (1.28, 0.153),
                2 => (1.17, 0.201),
                3 => (1.16, 0.272),
                4 => (0.85, 0.398),
                5 => (0.48, 0.655),
                _ => (0.088, 0.964),
            };
            ray * r + Y * (h * rise + 0.116)
        };
        // Seat the raised shingle edge directly on the wall plates.
        // The four rails meet at butt joints without sharing an end face.
        for sign in [-1., 1.] {
            self.slab(sign * 1.495, 0.068, 0., 0.204, 0.136, 3.194, OAK);
            self.slab(0., 0.068, sign * 1.495, 2.786, 0.136, 0.204, OAK);
        }
        let metal = if steep { COPPER } else { SLATE };
        for i in 0..count {
            let tone = metal.lit(0.91 + self.rand() * 0.16);
            for k in 0..6 {
                let a = course(i, k);
                let b = course(i + 1, k);
                let c = course(i + 1, k + 1);
                let d = course(i, k + 1);
                let f = match k {
                    0 => TEAK,
                    2 => BRASS,
                    _ => tone,
                };
                let under = Y * 0.062;
                self.panel([b, a, d, c], f);
                self.panel(
                    [c - under, d - under, a - under, b - under],
                    if k <= 2 { OAK } else { ASH },
                );
                if k == 0 {
                    self.panel([a, b, b - under, a - under], OAK);
                }
                if k >= 3 {
                    self.rod(a, d, 0.019, metal.lit(1.21))
                }
            }
            let a = course(i, 6);
            let b = course(i + 1, 6);
            let top = Y * (rise + 0.181);
            self.face([b, a, top], BRASS, X, 0.);
            self.face([a - Y * 0.062, b - Y * 0.062, top - Y * 0.062], OAK, X, 0.);
            if i % 2 == 0 {
                self.rod(
                    course(i, 0) * 0.965 - Y * 0.052,
                    course(i, 3) - Y * 0.084,
                    0.073,
                    OAK,
                );
                self.rod(course(i, 3) - Y * 0.084, top - Y * 0.105, 0.054, OAK);
            }
        }
    }
    fn hip(&mut self, t: usize, peak: f32, slope: f32) {
        // Sample the distance to the ridge. The corner uses two half-lines,
        // and the valley uses two intersecting full ridges. Break each square
        // along its change of slope to keep the hip straight at either pitch.
        let point = |x: f32, z: f32| {
            let dx = x.abs();
            let dz = z.abs();
            let run = match t {
                5 => dx.max(dz),
                6 => dx.min(dz),
                _ => dx.min(dz).max(x).max(-z),
            };
            vec3(x, peak - run * slope, z)
        };
        let n = 6;
        let step = BAY / n as f32;
        for i in -n..n {
            for j in -n..n {
                let x = i as f32 * step;
                let z = j as f32 * step;
                let mut p = [
                    point(x, z),
                    point(x, z + step),
                    point(x + step, z + step),
                    point(x + step, z),
                ];
                if i + j == -1 {
                    p.rotate_left(1)
                }
                let f = TEAK.lit(0.81 + 0.35 * self.rand());
                let up = Y * 0.078;
                let [a, b, c, d] = p;
                if i == j || i + j == -1 {
                    // Split along the hip so each half uses its own normal.
                    self.face([a + up, b + up, c + up], f, X, x);
                    self.face([a + up, c + up, d + up], f, X, x);
                    self.face([c, b, a], OAK, X, x);
                    self.face([d, c, a], OAK, X, x);
                } else {
                    self.panel(p.map(|v| v + up), f);
                    self.panel([d, c, b, a], OAK);
                }
                for (a, b) in [(a, b), (b, c), (c, d), (d, a)] {
                    if (a.x.abs() > BAY - 0.001 && b.x.abs() > BAY - 0.001)
                        || (a.z.abs() > BAY - 0.001 && b.z.abs() > BAY - 0.001)
                    {
                        self.panel([a, b, b + up, a + up], f)
                    }
                }
            }
        }
        for s in [-1., 1.] {
            for (a, b) in [
                (
                    vec3(s * 1.528, 0.071, -1.588),
                    vec3(s * 1.528, 0.071, 1.588),
                ),
                (
                    vec3(-1.462, 0.071, s * 1.528),
                    vec3(1.462, 0.071, s * 1.528),
                ),
            ] {
                self.stock(
                    a,
                    b,
                    (b - a).normalize().cross(Y) * 0.066,
                    Y * 0.071,
                    0.011,
                    OAK,
                );
            }
            for a in [-1., 1.] {
                let start = point(0., 0.) + Y * 0.063;
                let end = point(s * 1.545, a * 1.545) + Y * 0.063;
                self.rod(start, end, 0.093, if t == 6 { COPPER } else { OAK });
            }
            if t == 6 || t == 7 {
                let start = point(0., 0.) + Y * 0.063;
                for end in [point(s * 1.57, 0.), point(0., s * 1.57)] {
                    if (end.y - peak).abs() < 0.04 {
                        self.rod(start, end + Y * 0.063, 0.091, OAK)
                    }
                }
            }
        }
    }
}
