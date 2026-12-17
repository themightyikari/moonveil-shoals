//! Edge fittings for the beach workshop. All dimensions are relative to
//! the actual tile socket. Chamfered stock carries the same grain as a deck.
use super::*;

const FACE: f32 = 1.52;
const HEART: Vec3 = Vec3::new(0.46, 0.176, 0.063);
const AGED: Vec3 = Vec3::new(0.23, 0.151, 0.091);
const BRASS: Vec3 = Vec3::new(0.55, 0.32, 0.096);
const HEMP: Vec3 = Vec3::new(0.70, 0.49, 0.25);
const PATINA: Vec3 = Vec3::new(0.12, 0.232, 0.183);

impl Yard<'_> {
    pub(super) fn braces(&mut self) {
        match self.b.kind {
            43..=47 => self.piling(),
            48..=54 => self.lintel(),
            89..=93 => self.quay_rail(),
            _ => unreachable!("support dispatch"),
        }
    }

    fn brace_part(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, col: Vec3, style: f32) {
        let axis = (b - a).normalize_or_zero();
        let hint = if axis.y.abs() > 0.96 {
            self.b.side()
        } else {
            Vec3::Y
        };
        let bevel = if style == CORD {
            0.44 * h.min(w)
        } else {
            0.016f32.min(0.27 * h.min(w))
        };
        self.member(a, b, w, h, hint, col, style, bevel)
    }
    fn brace_nail(&mut self, x: f32, y: f32, z: f32) {
        let front = self.b.side() * (z - FACE).signum();
        let p = self.at(x, y, z);
        self.brace_part(
            p - front * 0.003,
            p + front * 0.005,
            0.037,
            0.037,
            BRASS,
            IRON,
        );
        self.peg(p + front * 0.007, front, 0.019)
    }
    fn post_collar(&mut self, x: f32, y: f32, width: f32, height: f32, col: Vec3) {
        let p = self.at(x, y, FACE);
        let span = Vec3::Y * height * 0.5;
        self.brace_part(p - span, p + span, width, width, col, IRON);
        for sign in [-1., 1.] {
            self.brace_nail(x, y, FACE + sign * width * 0.5)
        }
    }
    fn post_wrap(&mut self, x: f32, y: f32, width: f32) {
        let d = width + 0.025;
        for i in -2..=2 {
            let at = self.at(x, y + i as f32 * 0.021, FACE);
            self.member(
                at - Vec3::Y * 0.010,
                at + Vec3::Y * 0.010,
                d,
                d,
                self.b.side(),
                if i % 2 == 0 { HEMP } else { ROPE },
                CORD,
                0.024,
            );
        }
        // The end feeds back beneath the middle turns.
        for s in [-1., 1.] {
            let z = FACE + s * (d * 0.5 + 0.006);
            self.brace_part(
                self.at(x - width * 0.26, y - 0.05, z),
                self.at(x + width * 0.21, y + 0.05, z),
                0.021,
                0.021,
                HEMP,
                CORD,
            );
        }
    }
    fn piling(&mut self) {
        let kind = self.b.kind;
        let top = if kind == 44 { 2.50 } else { 1.1 };
        let w = match kind {
            44 => 0.245,
            45 => 0.176,
            46 => 0.172,
            47 => 0.206,
            _ => 0.223,
        };
        let xs: &[f32] = if kind == 45 { &[-0.82, 0.82] } else { &[0.] };
        for &x in xs {
            self.upright(
                x,
                FACE,
                -0.098,
                top - 0.052,
                w,
                if kind == 44 { HEART } else { FRAME },
            );
            self.upright(x, FACE, -0.084, 0.142, w + 0.062, AGED);
            self.post_collar(x, 0.147, w + 0.071, 0.063, METAL);
            self.post_wrap(x, top - 0.263, w);
            self.post_collar(x, top - 0.126, w + 0.024, 0.056, PATINA);
            self.upright(x, FACE, top - 0.094, top - 0.029, w + 0.051, PLANK);
            self.upright(x, FACE, top - 0.029, top, w + 0.017, END);
            for sign in [-1., 1.] {
                self.peg(self.at(x + sign * 0.061, top, FACE), Vec3::Y, 0.022);
            }
        }
        match kind {
            43 => self.post_wrap(0., 0.307, w),
            44 => {
                // Long spliced length with paired side cheeks and through-bolts.
                for s in [-1., 1.] {
                    let z = FACE + 0.138 * s;
                    self.beam(
                        self.at(0., 0.82, z),
                        self.at(0., 1.45, z),
                        0.159,
                        0.047,
                        PLANK,
                    );
                    for y in [0.88, 1.39] {
                        self.brace_nail(0., y, z + s * 0.0235)
                    }
                }
                for y in [0.971, 1.291] {
                    self.post_collar(0., y, 0.329, 0.072, METAL)
                }
            }
            45 => {
                // Splayed twin trestle with bronze-clad shoes.
                for y in [0.219, 0.899] {
                    self.run(-0.965, 0.965, y, FACE, 0.149, 0.126, PLANK);
                }
                for s in [-1., 1.] {
                    self.beam(
                        self.at(s * 0.764, 0.26, FACE),
                        self.at(s * 0.062, 0.857, FACE),
                        0.099,
                        0.095,
                        HEART,
                    );
                    self.brace_nail(s * 0.684, 0.219, FACE - 0.074);
                    self.brace_nail(s * 0.684, 0.899, FACE - 0.074);
                }
            }
            46 => {
                // Four carved flutes widen into the shoe.
                for n in [
                    self.b.side(),
                    -self.b.side(),
                    self.b.right(),
                    -self.b.right(),
                ] {
                    self.beam(
                        self.at(0., 0.149, FACE) + n * 0.132,
                        self.at(0., 0.632, FACE) + n * 0.057,
                        0.105,
                        0.071,
                        HEART,
                    );
                }
                self.upright(0., FACE, -0.087, 0.043, 0.35, PLANK);
                self.post_collar(0., 0.612, 0.196, 0.039, BRASS);
            }
            47 => {
                // Projecting capital with stepped mouldings.
                for (i, width) in [0.239, 0.276, 0.31, 0.344].into_iter().enumerate() {
                    let y = 0.632 + 0.047 * i as f32;
                    self.upright(
                        0.,
                        FACE,
                        y,
                        y + 0.047,
                        width,
                        if i % 2 == 0 { HEART } else { END },
                    );
                }
                self.post_collar(0., 0.604, w + 0.017, 0.066, PATINA);
                self.upright(0., FACE, 0.955, 1.025, 0.354, HEART);
                self.upright(0., FACE, 1.024, 1.098, 0.337, PLANK);
            }
            _ => unreachable!(),
        }
    }

    fn beam_strap(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let a = self.at(x - 0.035, y, FACE);
        let b = self.at(x + 0.035, y, FACE);
        self.brace_part(a, b, w + 0.017, h + 0.014, METAL, IRON);
        for s in [-1., 1.] {
            self.brace_nail(x, y, FACE + s * (w * 0.5 + 0.0085))
        }
    }
    fn lintel(&mut self) {
        let kind = self.b.kind;
        let x0 = if kind == 51 { 0. } else { -1.592 };
        let top = 2.455;
        let bottom = 1.964;
        if kind == 53 {
            self.beam(
                self.at(-1.533, bottom, FACE),
                self.at(1.533, top, FACE),
                0.142,
                0.142,
                HEART,
            );
            for s in [-1., 1.] {
                let y = if s > 0. { top } else { bottom };
                self.run(s * 1.28, s * 1.599, y, FACE, 0.18, 0.145, FRAME);
                self.beam_strap(s * 1.48, y, 0.18, 0.145);
            }
            return;
        }
        let inverted = kind == 50;
        let y = if inverted { bottom } else { top };
        self.run(x0, 1.592, y, FACE, 0.179, 0.146, FRAME);
        for x in [x0 + 0.148, 1.444] {
            self.beam_strap(x, y, 0.179, 0.146)
        }
        match kind {
            48 => {
                for sign in [-1., 1.] {
                    self.upright(1.498 * sign, FACE, 1.895, 2.416, 0.157, HEART);
                    self.beam(
                        self.at(1.454 * sign, 1.973, FACE),
                        self.at(0.81 * sign, 2.401, FACE),
                        0.142,
                        0.131,
                        PLANK,
                    );
                    self.post_collar(1.498 * sign, 1.951, 0.171, 0.063, METAL);
                    for s in [-1., 1.] {
                        self.brace_nail(1.344 * sign, 2.057, FACE + s * 0.071);
                        self.brace_nail(0.935 * sign, 2.325, FACE + s * 0.071);
                    }
                }
            }
            49 | 50 => {
                // Laminated curved brace with a second polished lip. A
                // continuous ribbon follows the arch including the spring.
                let rise = if inverted { -0.44 } else { 0.44 };
                for s in [-1., 1.] {
                    self.upright(s * 1.494, FACE, 1.904, 2.503, 0.156, FRAME);
                    self.post_collar(s * 1.494, y - rise, 0.163, 0.061, BRASS);
                }
                for i in 0..18 {
                    let arc = |k: u32| {
                        let u = k as f32 / 9. - 1.;
                        (u * 1.5, y - rise * (0.164 + 0.836 * u * u * u * u))
                    };
                    let (xa, ya) = arc(i);
                    let (xb, yb) = arc(i + 1);
                    let a = self.at(xa, ya, FACE);
                    let b = self.at(xb, yb, FACE);
                    let d = (b - a).normalize() * 0.011;
                    self.beam(a - d, b + d, 0.124, 0.114, PLANK);
                    for s in [-1., 1.] {
                        let q = self.b.side() * 0.068 * s;
                        self.brace_part(a - d + q, b + d + q, 0.02, 0.018, HEART, OAK);
                    }
                }
                self.beam_strap(0., y, 0.182, 0.146)
            }
            51 => {
                self.run(0.036, 1.561, 2.324, FACE, 0.116, 0.119, PLANK);
                for x in [0.209, 1.403] {
                    self.upright(x, FACE, 2.032, 2.321, 0.153, HEART);
                    self.post_wrap(x, 2.159, 0.153);
                    self.upright(x, FACE, 1.947, 2.061, 0.202, FRAME);
                    self.post_collar(x, 1.936, 0.178, 0.062, BRASS);
                }
            }
            52 => {
                self.run(-1.592, 1.592, bottom, FACE, 0.179, 0.146, PLANK);
                for x in [-1.445, 0., 1.445] {
                    self.upright(x, FACE, bottom, top, 0.129, HEART);
                    self.beam_strap(x, bottom, 0.179, 0.146);
                    self.post_wrap(x, 2.196, 0.129);
                }
                for s in [-1., 1.] {
                    self.beam(
                        self.at(s * 1.34, 2.018, FACE),
                        self.at(s * 0.1, 2.392, FACE),
                        0.079,
                        0.083,
                        AGED,
                    );
                }
            }
            54 => {
                for i in 0..6 {
                    let point = |j: i32| {
                        (
                            -1.46 + j as f32 * 2.92 / 6.,
                            if j % 2 == 0 { 2.422 } else { 1.971 },
                        )
                    };
                    let (xa, ya) = point(i);
                    let (xb, yb) = point(i + 1);
                    self.beam(
                        self.at(xa, ya, FACE),
                        self.at(xb, yb, FACE),
                        0.108,
                        0.094,
                        HEART,
                    );
                }
                for s in [-1., 1.] {
                    for sign in [-1., 1.] {
                        let a = self.at(-0.986, 1.971, FACE + s * 0.074 + sign * 0.011);
                        let b = self.at(0.986, 1.971, FACE + s * 0.074 + sign * 0.011);
                        self.brace_part(a, b, 0.03, 0.032, HEMP, CORD);
                    }
                }
                for x in [-0.973, 0., 0.973] {
                    self.run(x - 0.083, x + 0.083, 1.974, FACE, 0.182, 0.079, FRAME);
                    self.beam_strap(x, 1.974, 0.182, 0.079);
                }
            }
            _ => unreachable!(),
        }
    }

    fn rail_post(&mut self, x: f32, h: f32) {
        self.upright(x, FACE, 0., h - 0.051, 0.119, HEART);
        self.upright(x, FACE, 0.001, 0.168, 0.167, FRAME);
        self.post_collar(x, 0.163, 0.176, 0.048, PATINA);
        self.post_wrap(x, h - 0.173, 0.119);
        self.upright(x, FACE, h - 0.092, h - 0.042, 0.184, PLANK);
        self.upright(x, FACE, h - 0.042, h, 0.149, END);
        self.peg(self.at(x, h, FACE), Vec3::Y, 0.035);
    }
    fn quay_rail(&mut self) {
        match self.b.kind {
            89 => {
                let line = |x: f32| 0.733 + x * 0.154;
                self.rail_post(-1.49, line(-1.49) + 0.065);
                self.rail_post(1.49, line(1.49) + 0.065);
                for i in -4..=4 {
                    let x = i as f32 * 0.31;
                    self.upright(
                        x,
                        FACE,
                        0.112,
                        line(x),
                        0.063,
                        if i % 2 == 0 { PLANK } else { HEART },
                    );
                    self.brace_nail(x, 0.132, FACE - 0.049);
                }
                self.run(-1.478, 1.478, 0.123, FACE, 0.098, 0.084, FRAME);
                self.beam(
                    self.at(-1.569, line(-1.569), FACE),
                    self.at(1.569, line(1.569), FACE),
                    0.122,
                    0.094,
                    PLANK,
                );
            }
            90 => {
                self.rail_post(0., 1.046);
                self.upright(0., FACE, 0.31, 0.75, 0.146, AGED);
                for y in [0.313, 0.741] {
                    self.post_collar(0., y, 0.154, 0.058, BRASS)
                }
                for s in [-1., 1.] {
                    let p = self.at(0., 0.543, FACE + 0.083 * s);
                    self.brace_part(
                        p - Vec3::Y * 0.094,
                        p + Vec3::Y * 0.094,
                        0.083,
                        0.021,
                        PATINA,
                        IRON,
                    );
                    self.brace_nail(0., 0.543, FACE + 0.095 * s);
                }
            }
            91 => {
                for x in [-1.493, 0., 1.493] {
                    self.rail_post(x, 1.049);
                }
                for y in [0.202, 0.923] {
                    self.run(-1.576, 1.576, y, FACE, 0.121, 0.107, PLANK)
                }
                for s in [-1., 1.] {
                    for (x0, x1, z) in [(0.063, 1.43, FACE - 0.032), (1.43, 0.063, FACE + 0.032)] {
                        self.beam(
                            self.at(s * x0, 0.257, z),
                            self.at(s * x1, 0.87, z),
                            0.06,
                            0.081,
                            FRAME,
                        );
                    }
                    for p in [-1., 1.] {
                        self.brace_nail(0.747 * s, 0.56, FACE + 0.063 * p)
                    }
                    let x = 1.493 * s;
                    self.beam(
                        self.at(x, 0.923, FACE - 0.263),
                        self.at(x, 0.923, FACE),
                        0.122,
                        0.108,
                        PLANK,
                    );
                    self.beam(
                        self.at(x, 0.922, FACE - 0.206),
                        self.at(x, 0.716, FACE),
                        0.064,
                        0.066,
                        HEART,
                    );
                }
            }
            92 => {
                for x in [-1.495, 0., 1.495] {
                    self.rail_post(x, 1.041)
                }
                for sign in [-1., 1.] {
                    for (y, sag, w) in [(0.86, 0.182, 0.052), (0.477, 0.122, 0.034)] {
                        for j in 0..12 {
                            let point = |k: i32| {
                                let u = k as f32 / 12.;
                                (u * sign * 1.495, y - sag * 4. * u * (1. - u))
                            };
                            let (xa, ya) = point(j);
                            let (xb, yb) = point(j + 1);
                            self.brace_part(
                                self.at(xa, ya, FACE),
                                self.at(xb, yb, FACE),
                                w,
                                w,
                                HEMP,
                                CORD,
                            );
                        }
                    }
                }
                for x in [-1.495, 0., 1.495] {
                    self.post_wrap(x, 0.477, 0.119);
                }
            }
            93 => self.rail_hatch(),
            _ => unreachable!(),
        }
    }
    fn rail_hatch(&mut self) {
        for &x in &[-1.487, 1.487] {
            self.rail_post(x, 1.045)
        }
        let start = self.m.vtx.len();
        // Raised coaming and timber leaf with a long edge hinge.
        for i in 0..14 {
            let x = i as f32 * 0.202 - 1.313;
            self.beam(
                self.at(x, 0.047, FACE),
                self.at(x, 0.959, FACE),
                0.198,
                0.072,
                if i % 3 == 0 { END } else { PLANK },
            );
        }
        for y in [0.135, 0.865] {
            self.run(-1.423, 1.423, y, FACE - 0.059, 0.05, 0.095, FRAME);
            for x in [-1.313, -0.91, -0.51, -0.112, 0.51, 0.91, 1.313] {
                self.brace_nail(x, y, FACE - 0.085)
            }
        }
        self.run(-1.422, 1.422, 0.951, FACE, 0.108, 0.082, HEART);
        for x in [-1.138, 1.138] {
            self.brace_part(
                self.at(x, 0.089, FACE - 0.101),
                self.at(x, 0.539, FACE - 0.049),
                0.081,
                0.019,
                METAL,
                IRON,
            );
            for i in -2..=2 {
                let q = self.at(x + i as f32 * 0.049, 0.079, FACE - 0.116);
                self.brace_part(
                    q - self.b.right() * 0.024,
                    q + self.b.right() * 0.024,
                    0.067,
                    0.067,
                    if i % 2 == 0 { PATINA } else { BRASS },
                    IRON,
                );
            }
            for y in [0.149, 0.354, 0.495] {
                self.brace_nail(x, y, FACE - 0.116 + (y - 0.089) * 0.115)
            }
        }
        // Bronze pull ring, backing plate and saddle.
        self.brace_part(
            self.at(-0.106, 0.839, FACE - 0.092),
            self.at(0.106, 0.839, FACE - 0.092),
            0.022,
            0.137,
            PATINA,
            IRON,
        );
        for s in [-1., 1.] {
            self.brace_nail(s * 0.073, 0.853, FACE - 0.106)
        }
        self.brace_part(
            self.at(0., 0.853, FACE - 0.095),
            self.at(0., 0.853, FACE - 0.154),
            0.037,
            0.042,
            BRASS,
            IRON,
        );
        for i in 0..14 {
            let point = |k: i32| {
                let a = k as f32 * std::f32::consts::TAU / 14.;
                self.at(a.sin() * 0.091, 0.764 + a.cos() * 0.091, FACE - 0.146)
            };
            self.brace_part(point(i), point(i + 1), 0.022, 0.022, BRASS, IRON);
        }
        if self.b.toggled {
            // Rotate the leaf out over the water about its lower hinge.
            let hinge = self.at(0., 0.035, FACE);
            let rot = glam::Quat::from_axis_angle(self.b.right(), std::f32::consts::PI * 0.86);
            for v in &mut self.m.vtx[start..] {
                v.p = (hinge + rot * (Vec3::from_array(v.p) - hinge)).to_array();
                v.n = (rot * Vec3::from_array(v.n)).to_array();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frames_and_railings_follow_the_edge_at_each_rotation() {
        for kind in (43..=54).chain(89..=93) {
            for r in 0..4 {
                let b = Piece {
                    toggled: false,
                    kind,
                    r,
                    p: Vec3::new(317., 8., -96.),
                    offset: Vec3::ZERO,
                    legs: [0.; 4],
                };
                let mut m = Mesh::default();
                Yard {
                    b,
                    m: &mut m,
                    state: kind as u64,
                }
                .braces();
                assert!(m.idx.len() > 48 && m.idx.len() % 3 == 0);
                assert!(m.idx.iter().all(|&k| (k as usize) < m.vtx.len()));
                let (w, lo, hi) = b.edge_limits();
                for v in &m.vtx {
                    let p = Vec3::from(v.p) - b.p;
                    let n = Vec3::from(v.n);
                    assert!(p.is_finite() && n.is_normalized());
                    assert!(
                        p.dot(b.right()).abs() <= w + 0.022,
                        "piece {kind} beyond edge {p:?}"
                    );
                    assert!(
                        (p.dot(b.side()) - FACE).abs() <= 0.288,
                        "piece {kind} past socket {p:?}"
                    );
                    assert!(
                        (lo - 0.019..=hi + 0.019).contains(&p.y),
                        "piece {kind} off height {p:?}"
                    );
                }
            }
        }
    }
}
