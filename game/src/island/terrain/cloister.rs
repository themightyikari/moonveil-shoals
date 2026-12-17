//! The masonry uses the same closed solids as the rest of the terrain.
//! Every crossing, arch and stair has its own collision faces and shadow.
//! The three courts open onto a high gallery and a lower tidal bath.
use super::*;

impl Field {
    pub(super) fn cloister(&mut self, f: Court, s: Site, tint: Vec3, trim: Vec3) {
        let p = s.plan();
        let mut g = Rng::new(s.salt ^ 0x70726f63657373);
        let n = Plan::FOYER;
        let c = p.hall;
        let r = p.choir;
        let h = p.throne;
        let warm = vec3(1., 0.61, 0.23);
        let cool = vec3(0.16, 0.84, 0.89);
        // The forecourt carries the two old doorways. The staircases fork
        // below the balustrades and converge on the lantern in the centre.
        self.paved(f.shift(0., 0., -15.67), 18.38, 5.72, tint, &mut g);
        let length = -18.49 - (c + 4.46);
        self.paved(
            f.shift(0., 0., -18.49 - length * 0.5),
            4.2,
            length + 0.12,
            tint,
            &mut g,
        );
        self.paved(f.shift(0., 0., c), 10.97, 9.1, tint, &mut g);
        self.paved(f.shift(0., h, r), 10.97, 6.33, tint, &mut g);
        let (start, end) = p.spine();
        self.flight(f, start, end, 3.68, tint, trim);
        for q in [-1., 1.] {
            let deck = p.deck(q);
            let high = q == p.hand;
            let w = p.wing(q);
            let x = q * w;
            let glow = if high { warm } else { cool };
            let stone = if high {
                tint.lerp(BONE, 0.4)
            } else {
                tint.lerp(SLATE, 0.61)
            };
            let back = r - 2.8;
            let front = n + 2.24;
            // Apertures through the original rear wall, with a lintel
            // and a second glyph above each opening on its reverse face.
            let door = f.shift(q * 7.6, 0., -12.21);
            self.arc_frame(door, 1.35, 1.98, 1.52, tint, glow);
            self.course(
                door.shift(0., 4.96, 0.),
                vec3(3.42, 2.92, 1.42),
                SLATE,
                ROCK,
            );
            self.band(door.shift(0., 4.14, 0.75), 3.38, 0.37, &mut g);
            self.rose(
                Court::new(door.at(0., 4.78, -0.73), -f.front),
                0.81,
                8,
                true,
            );
            // Three connections per wing. The side toward the sea
            // takes the direct stair, the back one rises with the choir.
            let wing = f.shift(x, deck, (back + front) * 0.5);
            self.paved(wing, 4.12, front - back, stone, &mut g);
            for z in [n, c, r] {
                let (a, b) = p.stair(q, z);
                self.flight(f, a, b, 3.25, stone, glow);
                let head = Court::new(f.at(b.x, deck, z), -f.x * q);
                self.arc_frame(head, 1.51, 2.19, 0.78, stone, glow);
                for side in [-1., 1.] {
                    let ledge = head.shift(side * 1.76, 0., 0.);
                    self.course(ledge.shift(0., 4.9, 0.), vec3(0.58, 5.64, 0.66), stone, 52.);
                    self.course(
                        ledge.shift(0., 4.14, 0.),
                        vec3(0.87, 0.32, 0.94),
                        GOLD,
                        BRONZE,
                    );
                    self.tidal_lamp(ledge.shift(0., 2.19, 0.41), glow);
                }
            }
            // Seal the ends with the same material as the cut rock.
            for z in [back, front] {
                let wall = f.shift(x, deck, z);
                for j in 0..5 {
                    self.course(
                        wall.shift(0., j as f32 * 1.38 + 0.57, 0.),
                        vec3(4.83, 1.4, 0.66),
                        stone * g.range(0.68, 1.1),
                        52.,
                    );
                }
                let panel = Court::new(
                    wall.at(0., 2.05, if z == back { 0.37 } else { -0.37 }),
                    if z == back { f.front } else { -f.front },
                );
                // Each wing has a distinct sculptural marker visible from
                // the opposite threshold. Rays rise above the warm doors.
                // Nested shells face the pool at the end of the blue walk.
                self.course(panel, vec3(3.55, 2.76, 0.171), DEEP, ENAMEL);
                let seal = panel.shift(0., if high { -0.61 } else { 0.78 }, 0.13);
                if high {
                    for i in 0..17 {
                        let a = TAU * i as f32 / 34.;
                        let light = i % 4 == 0;
                        self.voussoir(
                            seal,
                            0.59,
                            if light { 1.53 } else { 1.34 },
                            0.24,
                            a,
                            a + 0.132,
                            if light { (glow, LIGHT) } else { (GOLD, BRONZE) },
                        );
                    }
                    self.planet(seal, 0.46, glow, LIGHT);
                    self.course(
                        seal.shift(0., -0.42, 0.),
                        vec3(3.53, 0.28, 0.36),
                        stone,
                        MARBLE,
                    );
                } else {
                    for k in 0..4 {
                        let radius = 0.55 + k as f32 * 0.301;
                        self.voussoir(
                            seal,
                            radius,
                            radius + 0.116,
                            0.18,
                            TAU * 0.526,
                            TAU * 0.974,
                            if k == 2 {
                                (glow, LIGHT)
                            } else {
                                (PATINA, BRONZE)
                            },
                        );
                    }
                    self.planet(seal, 0.31, BONE, MARBLE);
                }
                self.band(panel.shift(0., 1.65, 0.), 3.88, 0.31, &mut g);
            }
            // Arcades look into pools below each crossing. Guard stones
            // line the internal edge. Their amber or blue caps indicate
            // whether a passage returns high or low.
            for (a, b) in [(r, c), (c, n)] {
                let length = b - a - 3.76;
                let bays = (length / 2.1).ceil() as usize;
                let step = length / bays as f32;
                for i in 0..bays {
                    let z = a + 1.88 + step * (i as f32 + 0.5);
                    let foot = f.shift(x - q * 1.91, deck, z);
                    self.course(
                        foot.shift(0., 0.48, 0.),
                        vec3(0.36, 1.01, step + 0.03),
                        stone * 0.79,
                        52.,
                    );
                    self.course(
                        foot.shift(0., 1.02, 0.),
                        vec3(0.47, 0.16, step),
                        if i % 2 == 0 { PATINA } else { GOLD },
                        BRONZE,
                    );
                    if i % 2 == 1 {
                        self.course(foot.shift(0., 3.17, 0.), vec3(0.28, 4.47, 0.37), stone, 52.);
                        self.course(
                            foot.shift(0., 3.48, 0.),
                            vec3(0.49, 0.61, 0.55),
                            glow,
                            LIGHT,
                        );
                    }
                }
                self.course(
                    f.shift(x - q * 1.91, deck + 5.38, (a + b) * 0.5),
                    vec3(0.83, 0.76, b - a + 0.72),
                    stone,
                    ROCK,
                );
                // Hanging ceiling beams, alternating bronze and corroded
                // bronze collars. Gaps admit light from the upper court.
                for t in [0.24, 0.5, 0.76] {
                    let z = lerp(a, b, t);
                    let cross = f.shift(x, deck + 4.79, z);
                    self.course(cross, vec3(4.91, 0.42, 0.47), stone * 0.78, 52.);
                    if t == 0.5 {
                        self.course(
                            cross.shift(0., -0.47, 0.),
                            vec3(0.085, 1., 0.085),
                            GOLD,
                            BRONZE,
                        );
                        self.tidal_lamp(cross.shift(0., -1.12, 0.), glow);
                    }
                }
            }
            for (lo, hi) in [(back, c - 3.37), (c + 3.37, front)] {
                let midpoint = (lo + hi) * 0.5;
                let wall = f.shift(x + q * 2.17, deck, midpoint);
                for k in 0..6 {
                    let y = k as f32 * 1.26 + 0.48;
                    self.course(
                        wall.shift(0., y, 0.),
                        vec3(0.56, 1.28, hi - lo + 0.06),
                        stone * g.range(0.64, 1.),
                        52.,
                    );
                }
                let face = Court::new(wall.at(-q * 0.344, 0., 0.), -q * f.x);
                self.band(face.shift(0., 0.78, 0.), hi - lo, 0.27, &mut g);
                // Recessed reliquaries behind the archivists' walkway.
                let count = ((hi - lo) / 2.53).round() as usize;
                for j in 0..count {
                    let t = (j as f32 + 0.5) / count as f32 - 0.5;
                    let base = face.shift(t * (hi - lo), 0., 0.);
                    self.course(
                        base.shift(0., 2.36, 0.055),
                        vec3(1.72, 2.57, 0.23),
                        DEEP,
                        52.,
                    );
                    self.arc_frame(base.shift(0., 1.02, 0.14), 0.59, 1.26, 0.34, stone, glow);
                    let inset = base.shift(0., 2.17, 0.19);
                    if high {
                        self.rose(inset, 0.51, 7, false)
                    } else {
                        self.tidal_lamp(inset, glow)
                    }
                }
            }
            // Overlook and wading stairs occupy the broken outer walls.
            // Unlike the lower basin floor, the upper floor is dry.
            let ledge = Court::new(f.at(x + q * 4.81, deck, c), -f.x * q);
            self.reliquary(ledge, s, high, stone, glow, &mut g);
            // The crossing opens through a columned central court.
            for side in [-1., 1.] {
                let tower = f.shift(q * 3.64, 0., c + side * 3.22);
                self.fluted(tower, tint, trim, &mut g);
                self.course(tower.shift(0., 7.66, 0.), vec3(1.27, 2.84, 1.32), tint, 52.);
                self.course(
                    tower.shift(0., 8.66, 0.),
                    vec3(2.08, 0.36, 1.98),
                    PATINA,
                    BRONZE,
                );
                let lamp = tower.shift(-q * 0.91, 2.1, side * 0.48);
                self.tidal_lamp(lamp, trim);
            }
            let side_frame = Court::new(f.at(q * 3.64, 0., c), -q * f.x);
            self.arc_frame(side_frame, 2.55, 3.34, 0.71, tint, trim);
            // The first processional bridge crosses a narrow channel.
            let wd = -18.5 - (c + 4.48);
            self.course(
                f.shift(q * 1.97, 0.44, -18.5 - wd * 0.5),
                vec3(0.37, 0.92, wd + 0.14),
                SLATE,
                52.,
            );
            self.course(
                f.shift(q * 1.97, 0.97, -18.5 - wd * 0.5),
                vec3(0.46, 0.15, wd + 0.19),
                GOLD,
                BRONZE,
            );
            for sign in [-1., 1.] {
                // These low parapets leave the three approach lanes open.
                let z = c + sign * 4.32;
                self.course(
                    f.shift(q * 3.79, 0.46, z),
                    vec3(3.37, 0.96, 0.36),
                    tint,
                    52.,
                );
                self.course(
                    f.shift(q * 3.79, 0.96, z),
                    vec3(3.42, 0.11, 0.43),
                    PATINA,
                    BRONZE,
                );
                let ed = f.shift(q * 5.17, 0.48, c + sign * 3.07);
                self.course(ed, vec3(0.38, 1., 2.67), SLATE, 52.);
                self.course(ed.shift(0., 0.56, 0.), vec3(0.45, 0.13, 2.71), GOLD, BRONZE);
            }
            for (z, y, len) in [(-18.31, 0., 6.93), (r + 2.98, h, 3.28)] {
                self.course(
                    f.shift(q * (2.11 + len * 0.5), y + 0.42, z),
                    vec3(len, 0.9, 0.44),
                    SLATE,
                    ROCK,
                );
                self.course(
                    f.shift(q * (2.11 + len * 0.5), y + 0.91, z),
                    vec3(len + 0.08, 0.14, 0.5),
                    GOLD,
                    BRONZE,
                );
            }
        }
        for z in [c + 3.23, c - 3.23] {
            self.arc_frame(f.shift(0., 0., z), 2.85, 3.14, 0.69, tint, trim);
        }
        // An open clockwork globe hangs over a fully walkable floor.
        self.meridian(f.shift(0., 0., c), s, tint, trim);
        self.choir_wall(f.shift(0., h, r), s, tint, trim, &mut g);
        self.votive_stair(f, s, tint, trim);
    }

    // A pair of narrow, solid shelves leads to a recess above one flank
    // of the choir. Keep it clear of both side entrances and the aisle.
    fn votive_stair(&mut self, f: Court, s: Site, tint: Vec3, trim: Vec3) {
        let p = s.plan();
        let axis = f.shift(p.hand * 4.33, p.throne, p.choir);
        let mut last = 0.;
        for (index, (top, lip)) in crate::island::climbing::shelves(s).into_iter().enumerate() {
            let h = top - last;
            let panel = axis.shift(0., last, lip);
            let z = lip + 1.3;
            // Ashlar joints, a worn bronze edge and two inlaid footing
            // marks. All trim sits flush enough for the climber to pass.
            for j in 0..3 {
                let cy = h * (j as f32 + 0.5) / 3.;
                self.course(
                    panel.shift(0., cy, -z * 0.5),
                    vec3(1.91, h / 3., z),
                    tint * (0.62 + 0.12 * ((j + index) % 3) as f32),
                    52.,
                );
            }
            for side in [-1., 1.] {
                self.course(
                    panel.shift(side * 0.85, h * 0.5, 0.),
                    vec3(0.102, h, 0.066),
                    PATINA,
                    BRONZE,
                );
                for j in 0..3 {
                    let y = (j as f32 + 0.48) / 3. * h;
                    let x = side * if j == 1 { 0.28 } else { 0.38 };
                    self.course(
                        panel.shift(x, y, 0.),
                        vec3(0.29, 0.075, 0.079),
                        GOLD,
                        BRONZE,
                    );
                }
                self.course(
                    panel.shift(side * 0.56, h - 0.123, 0.027),
                    vec3(0.36, 0.055, 0.03),
                    trim,
                    LIGHT,
                );
                self.course(
                    panel.shift(side * 0.6, h - 0.008, -0.15),
                    vec3(0.47, 0.018, 0.083),
                    trim,
                    LIGHT,
                );
            }
            self.course(
                panel.shift(0., h - 0.047, 0.),
                vec3(1.97, 0.094, 0.082),
                GOLD,
                BRONZE,
            );
            last = top;
        }
    }

    // Continuous load-bearing slabs below the individual worn pavers.
    fn paved(&mut self, f: Court, width: f32, len: f32, color: Vec3, g: &mut Rng) {
        self.course(f.shift(0., -0.46, 0.), vec3(width, 0.7, len), SLATE, ROCK);
        let cols = (width / 1.72).ceil() as usize;
        let rows = (len / 1.78).ceil() as usize;
        let w = width / cols as f32;
        let l = len / rows as f32;
        for i in 0..cols {
            for j in 0..rows {
                let x = (i as f32 + 0.5) * w - width * 0.5;
                let z = (j as f32 + 0.5) * l - len * 0.5;
                self.course(
                    f.shift(x, -0.079, z),
                    vec3(w + 0.009, 0.158, l + 0.009),
                    color * g.range(0.68, 1.03),
                    MARBLE,
                );
            }
        }
        // Flooded undercroft. Sample nine points beneath each pier, so the
        // upper gallery reaches the actual bottom even over a scour pit.
        // Open spans between the piers let swimmers pass beneath the court.
        for q in [-1., 1.] {
            let x = q * (width * 0.5 - 0.43);
            let frame = f.shift(x, 0., 0.);
            self.course(
                frame.shift(0., -1.01, 0.),
                vec3(0.72, 0.65, len),
                SLATE,
                ROCK,
            );
            let bays = ((len - 1.) / 4.6).round().max(1.) as usize;
            let span = (len - 1.) / bays as f32;
            for j in 0..=bays {
                let z = span * (j as f32 - bays as f32 * 0.5);
                let foot = frame.shift(0., 0., z);
                self.footing(foot, 0.85, 0.86, -1.11);
                self.course(
                    foot.shift(0., -1.56, 0.),
                    vec3(1.02, 0.21, 1.03),
                    PATINA,
                    BRONZE,
                );
                if j < bays && span > 2.85 {
                    let radius = span * 0.5 - 0.33;
                    let arc = Court::new(frame.at(0., -1.17 - radius, z + span * 0.5), f.x * q);
                    for k in 0..9 {
                        let angle = k as f32 * TAU / 18.;
                        self.voussoir(
                            arc,
                            radius,
                            radius + 0.34,
                            0.78,
                            angle,
                            angle + TAU / 18. - 0.002,
                            if k == 4 {
                                (color, MARBLE)
                            } else {
                                (SLATE, ROCK)
                            },
                        );
                    }
                }
            }
        }
    }

    fn flight(&mut self, f: Court, a: Vec3, b: Vec3, width: f32, stone: Vec3, light: Vec3) {
        let delta = (b - a).with_y(0.);
        let length = delta.length();
        let steps = ((b.y - a.y).abs() / 0.16).round().max(1.) as usize;
        let d = length / steps as f32;
        // Endpoints are local to the temple. Rotate the horizontal run
        // into the court's world frame just like its starting point.
        let forward = (f.x * delta.x + f.front * delta.z) / length;
        let basis = Court::new(f.at(a.x, a.y, a.z), forward);
        for i in 0..steps {
            let y = (b.y - a.y) * (i as f32 + 0.5) / steps as f32;
            let step = basis.shift(0., y, (i as f32 + 0.5) * d);
            self.course(
                step.shift(0., -0.31, 0.),
                vec3(width, 0.62, d + 0.074),
                if i % 3 == 0 { stone * 0.77 } else { stone },
                MARBLE,
            );
            for q in [-1., 1.] {
                let post = step.shift(q * (width * 0.5 - 0.087), 0.27, 0.);
                self.course(post, vec3(0.244, 1.03, d + 0.042), SLATE, 52.);
                self.course(
                    post.shift(0., 0.544, 0.),
                    vec3(0.28, 0.106, d + 0.05),
                    if i % 4 == 1 { light } else { GOLD },
                    if i % 4 == 1 { LIGHT } else { BRONZE },
                );
            }
        }
    }

    // A real radial masonry arch, narrow metal lining and an emissive key.
    fn arc_frame(&mut self, f: Court, r: f32, spring: f32, depth: f32, stone: Vec3, trim: Vec3) {
        let wall = (r * 0.24).clamp(0.17, 0.46);
        for q in [-1., 1.] {
            let foot = f.shift(q * (r + wall * 0.5), 0., 0.);
            self.course(
                foot.shift(0., spring * 0.5, 0.),
                vec3(wall, spring + 0.03, depth),
                stone,
                MARBLE,
            );
            self.course(
                foot.shift(0., spring - 0.087, 0.),
                vec3(wall + 0.13, 0.16, depth + 0.16),
                GOLD,
                BRONZE,
            );
        }
        let part = if r < 1. { 7 } else { 13 };
        let angle = TAU * 0.5 / part as f32;
        for i in 0..part {
            let k = i as f32 * angle;
            self.voussoir(
                f.shift(0., spring, 0.),
                r,
                r + wall,
                depth,
                k,
                k + angle - 0.002,
                (if i % 4 == 0 { stone * 0.69 } else { stone }, MARBLE),
            );
            self.voussoir(
                f.shift(0., spring, depth * 0.5 + 0.033),
                r + wall * 0.25,
                r + wall * 0.47,
                0.092,
                k,
                k + angle - 0.004,
                if i == part / 2 {
                    (trim, LIGHT)
                } else {
                    (GOLD, BRONZE)
                },
            );
        }
    }

    fn reliquary(&mut self, f: Court, s: Site, high: bool, stone: Vec3, glow: Vec3, g: &mut Rng) {
        let down = if high { 0.32 } else { -2.88 - s.plan().dark };
        let side = if high { GOLD } else { PATINA };
        // The lower shelf is below mean sea level but remains walkable.
        self.paved(f.shift(0., down, 0.55), 6.82, 1.38, stone, g);
        let steps = (down.abs() / 0.16).round().max(1.) as usize;
        let d = 1.73 / steps as f32;
        for j in 0..steps {
            let y = down * (j as f32 + 0.5) / steps as f32;
            self.course(
                f.shift(0., y - 0.26, 2.8 - (j as f32 + 0.5) * d),
                vec3(6.83, 0.52, d + 0.064),
                stone,
                MARBLE,
            );
        }
        for q in [-1., 1.] {
            self.course(
                f.shift(q * 3.43, 2.25, 1.24),
                vec3(0.63, 8.41, 3.82),
                stone,
                52.,
            );
            let column = f.shift(q * 2.87, 0., 2.48);
            self.course(
                column.shift(0., 2.41, 0.),
                vec3(0.61, 5.13, 0.67),
                stone,
                52.,
            );
            self.course(
                column.shift(0., 0.47, 0.),
                vec3(0.92, 0.28, 0.91),
                side,
                BRONZE,
            );
            self.tidal_lamp(column.shift(0., 1.82, 0.43), glow);
        }
        for i in 0..7 {
            self.course(
                f.shift(0., i as f32 * 1.29 - 1.41, -0.32),
                vec3(7., 1.32, 0.69),
                stone * g.range(0.49, 0.93),
                ROCK,
            );
        }
        self.arc_frame(f.shift(0., 0., 0.48), 2.46, 2.17, 0.92, stone, glow);
        self.band(f.shift(0., 5.33, 0.16), 6.41, 0.49, g);
        if high {
            // A bronze calendar with an off-centre lunar dial. The massive
            // plaque and its folded enclosure distinguish it from the lamps.
            let base = f.shift(0., 2.59, 0.13);
            self.sun_disc(base, 1.89, 19 + s.kind * 3);
            self.rose(base.shift(0., 0., 0.51), 0.62, 13, true);
            let t = s.plan().phase;
            self.rose(
                base.shift(t.cos() * 1.12, t.sin() * 1.12, 0.35),
                0.33,
                7,
                true,
            );
        } else {
            let back = f.shift(0., 1.56, 0.18);
            self.rose(back, 1.46, 12, true);
            for j in -3..=3 {
                let w = j as f32;
                let at = f.shift(w * 0.69, down, 0.69);
                let height = 0.86 + 0.57 * w.abs();
                self.course(
                    at.shift(0., height * 0.5, 0.),
                    vec3(0.46, height, 0.63),
                    DEEP,
                    52.,
                );
                self.course(
                    at.shift(0., height, 0.),
                    vec3(0.55, 0.13, 0.68),
                    side,
                    BRONZE,
                );
                self.planet(at.shift(0., height + 0.19, 0.), 0.123, glow, LIGHT);
            }
        }
    }

    fn planet(&mut self, f: Court, r: f32, pigment: Vec3, mat: f32) {
        let first = self.v.len() as u32;
        let (n, m) = (18u32, 10u32);
        self.push(f.at(0., -r, 0.), pigment, mat, 0.74);
        for j in 1..m {
            let (sy, h) = (TAU * (j as f32 / m as f32 - 0.5) * 0.5).sin_cos();
            for k in 0..n {
                let (sz, sx) = (TAU * k as f32 / n as f32).sin_cos();
                self.push(
                    f.at(sx * h * r, sy * r, sz * h * r),
                    pigment,
                    mat,
                    0.91 + sy * 0.09,
                );
            }
        }
        let top = self.v.len() as u32;
        self.push(f.at(0., r, 0.), pigment, mat, 1.);
        for i in 0..n {
            let k = (i + 1) % n;
            let low = first + 1;
            self.face(first, low + i, low + k);
            for j in 0..m - 2 {
                let id = low + j * n;
                self.quad(id + i, id + n + i, id + n + k, id + k);
            }
            self.face(top, top - n + k, top - n + i);
        }
        self.finish(first);
    }

    fn meridian(&mut self, f: Court, s: Site, tint: Vec3, trim: Vec3) {
        let p = s.plan();
        let hub = f.shift(0., 5.31, 0.);
        let axis = |a: f32| f.x * a.cos() + f.front * a.sin();
        // A stepped tambour links the four capitals and carries the eight
        // suspension arms. Its inner edge is open to the sun.
        for i in 0..24 {
            let angle = TAU * i as f32 / 24.;
            let part = Court::new(f.base, axis(angle));
            self.course(part.shift(0., 8.1, 3.94), vec3(1.19, 0.68, 1.39), tint, 52.);
            self.course(
                part.shift(0., 7.73, 3.31),
                vec3(0.92, 0.19, 0.38),
                PATINA,
                BRONZE,
            );
            self.course(
                part.shift(0., 7.59, 3.53),
                vec3(0.95, 0.14, 0.36),
                if i % 3 == 0 { trim } else { GOLD },
                if i % 3 == 0 { LIGHT } else { BRONZE },
            );
            if i % 3 == 0 {
                self.course(part.shift(0., 7.07, 4.07), vec3(0.78, 1.57, 0.8), tint, 52.);
            }
            // The inlaid compass is nearly flush with the walking surface.
            let major = i % 6 == 0;
            self.course(
                part.shift(0., 0.009, 2.35),
                vec3(0.605, 0.021, 0.085),
                PATINA,
                BRONZE,
            );
            self.course(
                part.shift(0., 0.012, if major { 1.86 } else { 2.06 }),
                vec3(
                    if major { 0.116 } else { 0.058 },
                    0.028,
                    if major { 0.79 } else { 0.25 },
                ),
                if major { trim } else { GOLD },
                if major { LIGHT } else { BRONZE },
            );
        }
        // Eight corbelled arms surround an actual light shaft in the hill.
        // The centre hangs from the lintels rather than floating in the air.
        for i in 0..8 {
            let a = i as f32 * TAU / 8. + TAU / 16.;
            let span = Court::new(f.base, axis(a));
            let foot = span.shift(0., 0., 2.25);
            self.course(
                foot.shift(0., 0.007, 0.),
                vec3(0.13, 0.026, 3.08),
                GOLD,
                BRONZE,
            );
            self.course(
                foot.shift(0., 0.013, 1.17),
                vec3(0.32, 0.034, 0.22),
                trim,
                LIGHT,
            );
            let top = span.shift(0., 8.02, 3.64);
            self.course(top, vec3(0.43, 0.58, 2.07), tint, MARBLE);
            self.course(
                top.shift(0., -0.34, -0.34),
                vec3(0.54, 0.21, 1.69),
                GOLD,
                BRONZE,
            );
            self.course(
                top.shift(0., -1.21, -0.97),
                vec3(0.069, 2.04, 0.069),
                PATINA,
                BRONZE,
            );
            self.tidal_lamp(top.shift(0., -2.3, -0.97), trim);
        }
        for j in 0..3 {
            let frame = Court::new(hub.base, axis(p.phase + j as f32 * TAU / 6.));
            let r = 1.56 + 0.307 * j as f32;
            let n = 28 + 4 * j;
            for i in 0..n {
                let a = TAU * i as f32 / n as f32;
                self.voussoir(
                    frame,
                    r,
                    r + 0.092,
                    0.128,
                    a,
                    a + TAU / n as f32 - 0.002,
                    if i % 7 == 2 {
                        (trim, LIGHT)
                    } else if j == 1 {
                        (PATINA, BRONZE)
                    } else {
                        (GOLD, BRONZE)
                    },
                );
            }
            for dir in [-1., 1.] {
                self.planet(
                    frame.shift(dir * r, 0., 0.),
                    0.187,
                    if j == 1 { BONE } else { trim },
                    if j == 1 { MARBLE } else { LIGHT },
                );
            }
        }
        // Suspension under an architrave spanning the open dome.
        self.course(
            f.shift(0., 8.04, 0.),
            vec3(7.76, 0.27, 0.39),
            PATINA,
            BRONZE,
        );
        self.course(
            f.shift(0., 6.83, 0.),
            vec3(0.074, 2.42, 0.074),
            GOLD,
            BRONZE,
        );
        self.planet(hub, 0.59, trim, LIGHT);
        self.planet(hub.shift(0.63, 0.26, 0.), 0.21, BONE, MARBLE);
        for j in 0..12 {
            let arm = Court::new(hub.base, axis(j as f32 * TAU / 12.));
            self.course(
                arm.shift(0., 0., 0.9),
                vec3(0.079, 0.11, 0.81),
                GOLD,
                BRONZE,
            );
            self.planet(arm.shift(0., 0., 1.25), 0.118, tint, BRONZE);
        }
    }

    fn choir_wall(&mut self, f: Court, s: Site, stone: Vec3, glow: Vec3, g: &mut Rng) {
        let wall = f.shift(0., 0., -3.06);
        for j in 0..6 {
            self.course(
                wall.shift(0., j as f32 * 1.34 + 0.54, -0.31),
                vec3(11.3, 1.35, 0.78),
                stone * g.range(0.45, 0.84),
                52.,
            );
        }
        self.arc_frame(wall.shift(0., 0., 0.46), 3.04, 2.71, 1.08, stone, glow);
        self.band(wall.shift(0., 6.64, 0.11), 10.27, 0.57, g);
        for q in [-1., 1.] {
            let plinth = wall.shift(q * 4.33, 0., 0.79);
            self.course(
                plinth.shift(0., 3.72, 0.),
                vec3(0.96, 7.76, 0.94),
                stone,
                ROCK,
            );
            for y in [0.37, 1.39, 4.17, 6.34] {
                self.course(
                    plinth.shift(0., y, 0.),
                    vec3(1.21, 0.237, 1.24),
                    GOLD,
                    BRONZE,
                );
            }
            self.tidal_lamp(plinth.shift(0., 2.84, 0.64), glow);
            self.band(plinth.shift(0., 4.63, 0.49), 1.09, 0.21, g);
            // Tiered candle stands on the sides of the aisle. They sit
            // behind the passage between both flights of stairs.
            for i in 0..3 {
                let k = i as f32;
                let stand = wall.shift(q * (1.86 + 0.53 * k), 0., 1.21);
                let y = 0.35 + 0.38 * k;
                self.course(stand.shift(0., y * 0.5, 0.), vec3(0.39, y, 0.45), DEEP, 52.);
                self.course(
                    stand.shift(0., y, 0.),
                    vec3(0.48, 0.096, 0.48),
                    GOLD,
                    BRONZE,
                );
                self.planet(stand.shift(0., y + 0.16, 0.), 0.134, glow, LIGHT);
            }
        }
        match s.kind {
            0 => {
                // The navigators' chart traces the moon's changing position.
                let chart = wall.shift(0., 2.86, 0.17);
                self.rose(chart, 2.09, 17, true);
                for i in 0..44 {
                    let a = i as f32 * TAU / 44.;
                    self.voussoir(
                        chart,
                        2.23,
                        2.35,
                        0.163,
                        a,
                        a + TAU / 44.,
                        if i % 4 == 1 {
                            (PATINA, BRONZE)
                        } else {
                            (GOLD, BRONZE)
                        },
                    );
                    self.voussoir(
                        chart,
                        2.51,
                        if i % 4 == 1 { 2.77 } else { 2.61 },
                        0.117,
                        a,
                        a + 0.026,
                        (BONE, MARBLE),
                    );
                }
                for i in 0..11 {
                    let a = i as f32 * TAU / 11. + s.plan().phase;
                    let bead = wall.shift(2.32 * a.cos(), 2.86 + 2.32 * a.sin(), 0.22);
                    self.planet(
                        bead,
                        0.124 + 0.036 * (i % 4) as f32,
                        if i % 3 == 0 { glow } else { BONE },
                        if i % 3 == 0 { LIGHT } else { MARBLE },
                    );
                }
            }
            1 => {
                for q in [-1., 1.] {
                    let face = wall.shift(1.23 * q, 2.78 + 0.6 * q, 0.21);
                    self.sun_disc(face, 1.33, 18);
                    self.rose(face.shift(0., 0., 0.37), 0.47, 11, true);
                }
                self.band(wall.shift(0., 0.58, 0.14), 5.65, 0.32, g);
            }
            _ => {
                self.rose(wall.shift(0., 3.25, 0.13), 1.63, 20, false);
                self.course(
                    wall.shift(0., 5.19, 1.04),
                    vec3(4.04, 0.29, 0.58),
                    PATINA,
                    BRONZE,
                );
                for j in -3..=3 {
                    let k = j as f32;
                    let fall = 1.79 + 0.49 * k.abs() + 0.19 * k.sin();
                    let cap = wall.shift(0.62 * k, 5.14, 1.04);
                    self.course(
                        cap.shift(0., -fall * 0.5, 0.),
                        vec3(0.047, fall, 0.047),
                        GOLD,
                        BRONZE,
                    );
                    self.tidal_lamp(cap.shift(0., -fall, 0.), glow);
                }
            }
        }
    }
}
