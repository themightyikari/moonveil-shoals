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
            for i in -9..9 {
                let x = (i as f32 + 0.5) * 3.2 / 18.;
                self.post(x, 0., 0., peak - x.abs() * slope, 0.176, 0.102, PINE)
            }
            self.rail(-BAY, BAY, 0.048, 0., 0.096, 0.171, OAK);
            for sign in [-1., 1.] {
                self.rod(vec3(sign * 1.554, 0.056, 0.), Y * peak, 0.118, OAK);
                for z in [0.076, -0.076] {
                    self.rod(
                        vec3(sign * 0.78, 0.069, z),
                        vec3(0., rise * 0.82, z),
                        0.062,
                        ASH,
                    )
                }
            }
            self.post(0., 0., 0., peak, 0.132, 0.228, OAK);
            return;
        }
        if matches!(t, 5..=7) {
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
            for z in [-1.538, -0.768, 0., 0.768, 1.538] {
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
    fn rail_for_roof(&mut self, a: Vec3, b: Vec3, f: Finish) {
        self.stock(a, b, X * 0.072, Y * 0.069, 0.011, f)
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
