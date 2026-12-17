//! Cut each real plank to its own chord. Floor contact uses the same
//! silhouette and opening radii as these boards.
use super::*;
impl Yard<'_> {
    pub(super) fn bankwork(&mut self) {
        let b = self.b;
        if b.stair() {
            self.flight();
            return;
        }
        let (w, d) = b.local_half();
        for (i, &post) in POSTS.iter().enumerate() {
            let q = b.p + b.pile(post);
            let foot = q - Vec3::Y * (b.legs[i] + 0.12).max(0.28);
            self.beam(foot, q - Vec3::Y * 0.065, 0.174, 0.174, FRAME);
            for dy in [0.197, 0.23, 0.263] {
                let p = q - Vec3::Y * dy;
                self.member(
                    p,
                    p - Vec3::Y * 0.028,
                    0.199,
                    0.199,
                    b.side(),
                    ROPE,
                    CORD,
                    0.019,
                )
            }
        }
        let count = (d * 12.5).round() as i32;
        let pitch = 2. * d / count as f32;
        for row in 0..count {
            let z = -d + (row as f32 + 0.5) * pitch;
            let (mut a, mut h) = (-w, w);
            let rise = match b.kind {
                39 => -0.15 * (1. - (z.abs() / d)),
                40 => 0.16 * (1. - (z.abs() / d)),
                _ => 0.,
            };
            let mut well = 0.;
            match b.kind {
                33 => h = -z,
                34 => h = h.min(2.12 - z),
                35 => {
                    h = h.min(2.27 - z.abs());
                    a = -h
                }
                36 if z.abs() < 0.60 => well = 0.6,
                37 if z.abs() < 0.72 => well = (0.72 * 0.72 - z * z).sqrt(),
                _ => {}
            }
            let width = pitch - if b.kind == 38 { 0.038 } else { 0.006 };
            let ends = if well > 0. {
                [(a, -well), (well, h)]
            } else {
                [(a, h), (h, h)]
            };
            for (l, r) in ends {
                if r - l < 0.04 {
                    continue;
                }
                let y = rise - 0.045;
                self.run(
                    l,
                    r,
                    y,
                    z,
                    width,
                    0.09,
                    if row % 5 == 0 { END } else { PLANK },
                );
                if r - l > 0.22 {
                    for x in [l + 0.09, r - 0.09] {
                        self.peg(self.at(x, rise, z), Vec3::Y, 0.024)
                    }
                }
            }
        }
        let mut trim = |x: f32, z: f32, xx: f32, zz: f32, top: bool| {
            let y = if top { 0.012 } else { -0.138 };
            self.beam(
                self.at(x, y, z),
                self.at(xx, y, zz),
                if top { 0.084 } else { 0.138 },
                if top { 0.025 } else { 0.14 },
                if top { END } else { FRAME },
            );
        };
        // Ring joists follow clipped corners. No support crosses a well.
        let hull = match b.kind {
            33 => vec![(-w, -d), (w, -d), (-w, d)],
            34 => vec![(-w, -d), (w, -d), (w, 0.52), (0.52, d), (-w, d)],
            35 => vec![
                (-0.67, -d),
                (0.67, -d),
                (w, -0.67),
                (w, 0.67),
                (0.67, d),
                (-0.67, d),
                (-w, 0.67),
                (-w, -0.67),
            ],
            _ => vec![(-w, -d), (w, -d), (w, d), (-w, d)],
        };
        for j in 0..hull.len() {
            let ((x, z), (u, v)) = (hull[j], hull[(j + 1) % hull.len()]);
            trim(x * 0.952, z * 0.952, u * 0.952, v * 0.952, false);
            if !matches!(b.kind, 39 | 40) {
                trim(x * 0.97, z * 0.97, u * 0.97, v * 0.97, true)
            }
        }
        if b.kind == 36 {
            for s in [-0.63, 0.63] {
                trim(s, -0.67, s, 0.67, true);
                trim(-0.64, s, 0.64, s, true)
            }
        }
        if b.kind == 37 {
            let point = |i: i32| {
                let a = i as f32 * std::f32::consts::TAU / 28.;
                (0.756 * a.sin(), 0.756 * a.cos())
            };
            for i in 0..28 {
                let ((x, z), (u, v)) = (point(i), point(i + 1));
                trim(x, z, u, v, true);
                trim(x, z, u, v, false)
            }
        }
        for x in [-1., 1.] {
            let x = x * (w - 0.25);
            let end = match b.kind {
                33 => -x,
                34 => (2.12 - x).min(d),
                35 => 2.27 - x.abs(),
                _ => d,
            };
            self.beam(
                self.at(x, -0.156, if b.kind == 35 { -end } else { -d }),
                self.at(x, -0.156, end),
                0.145,
                0.18,
                FRAME,
            )
        }
    }
    fn flight(&mut self) {
        let b = self.b;
        let ladder = b.kind >= 86;
        let mut last = None;
        for (i, (p, w, d)) in b.treads().enumerate() {
            let at =
                |x: f32, y: f32| b.p + b.right() * (p.x + x) + Vec3::Y * (p.y + y) + b.side() * p.z;
            let plank = if i % 3 == 0 { END } else { PLANK };
            if d > 0.5 && w > 0.5 {
                for j in 0..7 {
                    self.run(
                        p.x - w / 2.,
                        p.x + w / 2.,
                        p.y - 0.04,
                        p.z + (j as f32 - 3.) * d / 7.,
                        d / 7. - 0.006,
                        0.08,
                        plank,
                    )
                }
            } else {
                self.run(p.x - w / 2., p.x + w / 2., p.y - 0.04, p.z, d, 0.08, plank)
            }
            for s in [-1., 1.] {
                let x = s * (w * 0.5 - 0.07);
                self.peg(at(x, 0.), Vec3::Y, 0.031);
                if ladder && b.kind == 88 {
                    self.member(
                        at(x, -0.072),
                        at(x, 0.028),
                        0.086,
                        0.134,
                        b.side(),
                        ROPE,
                        CORD,
                        0.012,
                    )
                }
            }
            if !ladder {
                let base = at(0., -0.112);
                let prev = last.unwrap_or(base + Vec3::Y * 0.16 - b.side() * 0.18);
                self.beam(prev, base, 0.17, 0.17, FRAME);
                last = Some(base);
                if b.kind == 82 && i % 4 == 0 {
                    self.upright(p.x - 0.51, p.z, p.y - 0.10, p.y + 0.86, 0.079, FRAME);
                    if i > 0 {
                        self.beam(
                            at(-0.51, 0.84),
                            at(-0.51, 1.52) - b.side() * 0.96,
                            0.07,
                            0.07,
                            END,
                        )
                    }
                }
            }
        }
        if ladder {
            let bottom = b.treads().last().unwrap().0;
            for s in [-1., 1.] {
                let x = s * 0.365;
                let rope = b.kind == 88;
                let r = if rope { 0.047 } else { 0.082 };
                self.member(
                    self.at(x, 0.23, HALF - 0.11),
                    self.at(x, bottom.y - 0.18, bottom.z + 0.09),
                    r,
                    r,
                    b.side(),
                    if rope { ROPE } else { FRAME },
                    if rope { CORD } else { OAK },
                    0.018,
                );
                self.upright(x, HALF - 0.068, 0., 0.58, 0.071, END)
            }
        }
    }
}
