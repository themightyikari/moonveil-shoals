//! The ship's crest repeats the pearl and its orbital bands at Pearl Court.
//! All dimensions are in the unlisted ship frame, including the rigging.
use super::*;

const OAK: f32 = 0.;
const GILT: f32 = 2.;
const HEMP: f32 = 3.;
const NACRE: f32 = 5.;

fn trim(
    mb: &mut Mb,
    n: usize,
    sides: u32,
    rgb: u32,
    kind: f32,
    profile: impl Fn(f32) -> (Vec3, f32),
) {
    let (points, radii): (Vec<_>, Vec<_>) = (0..=n).map(|i| profile(i as f32 / n as f32)).unzip();
    let color = hex(rgb);
    let start = mb.verts.len() as u32;
    tube(
        mb,
        &points,
        &radii,
        sides,
        &|t| {
            let patina = smoothstep(0.72, 0.98, (16.1 * t + points[0].x * 5.7).sin());
            let tint = if kind == GILT {
                mix3(color, hex(0x3c837e), patina * 0.45)
            } else {
                color
            };
            mul3(tint, 0.89 + 0.11 * (11.5 * t).cos())
        },
        8.,
        &|_| [0., kind, 0., 0.],
        true,
    );
    // The common tube helper closes its tip. Close the exposed sockets of
    // broken trim as well, since the camera can approach from either side.
    let axis = (points[0] - points[1]).normalize();
    let foot = mb.v(points[0], axis, color, 8., [0., kind, 0., 0.]);
    for j in 0..sides {
        mb.tri(start + (j + 1) % sides, start + j, foot);
    }
}

fn run(mb: &mut Mb, a: Vec3, b: Vec3, radii: [f32; 2], color: u32, kind: f32) {
    trim(mb, 4, 10, color, kind, |t| {
        (a.lerp(b, t), lerp(radii[0], radii[1], t))
    })
}

fn crescent(mb: &mut Mb) {
    let center = Vec3::new(6.25, 1.134, 0.);
    // A thick convex face and two raised rims taper all the way into the
    // curling horns. Leave the worn blue-green casting exposed in the middle.
    let arc = |u: f32| {
        let angle = lerp(0.86, 5.17, u);
        let r = Vec3::new(angle.cos(), angle.sin(), 0.);
        let arch = (PI * u).sin().max(0.).powf(0.73);
        let radius = 0.495 - 0.119 * arch;
        let width = 0.009 + 0.13 * arch;
        let depth = 0.011 + 0.087 * arch;
        (center + r * radius, r, width, depth)
    };
    const N: u32 = 56;
    const S: u32 = 24;
    let start = mb.verts.len() as u32;
    for i in 0..=N {
        let u = i as f32 / N as f32;
        let (p, r, w, d) = arc(u);
        for j in 0..S {
            let a = TAU * j as f32 / S as f32;
            let n = (r * (a.cos() / w) + Vec3::Z * (a.sin() / d)).normalize();
            let pos = p + r * (w * a.cos()) + Vec3::Z * (d * a.sin());
            let gild =
                smoothstep(0.42, 0.75, a.cos().abs()).max(smoothstep(0.32, 0.48, (u - 0.5).abs()));
            let metal = mix3(hex(0x18535c), hex(0xe0a25e), gild);
            mb.v(pos, n, metal, 8., [0., GILT, 0., 0.]);
            if i > 0 {
                let k = start + (i - 1) * S;
                let next = (j + 1) % S;
                mb.quad(k + j, k + S + j, k + S + next, k + next);
            }
        }
    }
    for (u, edge, sign) in [(0., start, -1.), (1., start + N * S, 1.)] {
        let (p, r, _, _) = arc(u);
        let normal = Vec3::Z.cross(r) * sign;
        let apex = mb.v(
            p + normal * 0.017,
            normal,
            hex(0xf4cb84),
            8.,
            [0., GILT, 0., 0.],
        );
        for j in 0..S {
            let a = edge + j;
            let b = edge + (j + 1) % S;
            if sign < 0. {
                mb.tri(a, b, apex);
            } else {
                mb.tri(b, a, apex);
            }
        }
    }
    for side in [-1., 1.] {
        for rim in [-1., 1.] {
            trim(mb, 52, 7, 0xffd187, GILT, |u| {
                let (p, r, w, d) = arc(u);
                (
                    p + r * (rim * w * 0.69) + Vec3::Z * (side * d * 0.72),
                    0.004 + 0.079 * w,
                )
            });
        }
        // A hammered row of rivets along the inlaid center line.
        for i in 0..11 {
            if side > 0. && i == 7 {
                continue;
            }
            let u = 0.16 + 0.066 * i as f32;
            let (p, _, w, d) = arc(u);
            let delta = Vec3::Z * side;
            run(
                mb,
                p + delta * (d - 0.007),
                p + delta * (d + 0.012),
                [w * 0.167, w * 0.12],
                0xe1ba72,
                GILT,
            );
        }
    }
    // A small openwork gimbal supports the glint of nacre. Its two hoops
    // touch the inner rim at the back and sit at different angles end-on.
    let ring = center - Vec3::X * 0.034;
    for k in 0..2 {
        let axis = if k == 0 {
            Vec3::Y
        } else {
            Vec3::new(0., 0.413, 0.911).normalize()
        };
        trim(mb, 40, 9, 0xf1bf74, GILT, |u| {
            let a = TAU * u;
            (ring + (Vec3::X * a.cos() + axis * a.sin()) * 0.215, 0.014)
        });
    }
    run(
        mb,
        ring - Vec3::X * 0.22,
        ring + Vec3::X * 0.215,
        [0.015, 0.011],
        0xf0c688,
        GILT,
    );
    trim(mb, 18, 24, 0x9ae6ee, NACRE, |u| {
        let a = (u - 0.5) * 3.125;
        (ring + Vec3::X * (a.sin() * 0.114), 0.115 * a.cos())
    });
}

fn cheeks(mb: &mut Mb, side: f32) {
    // Gilded feathers follow the curvature of the skin rather than lying
    // in one flat plane. A short section is missing from the port cheek.
    let at = |x: f32, h: f32, d: f32| skin(x, h, side) + Vec3::Z * (side * d);
    let sweep = |u: f32| {
        let x = lerp(4.11, 5.755, u);
        let h = 0.55 + 0.239 * u - 0.066 * (5.1 * u).sin();
        (x, h)
    };
    for (a, b) in if side > 0. {
        [(0., 0.185), (0.19, 1.)]
    } else {
        [(0., 0.385), (0.485, 1.)]
    } {
        trim(mb, 30, 9, 0xca965d, GILT, |t| {
            let u = lerp(a, b, t);
            let (x, h) = sweep(u);
            (at(x, h, 0.029), 0.009 + u * 0.033)
        });
    }
    for i in 0..5 {
        let u = 0.406 + 0.129 * i as f32;
        if side < 0. && i == 0 {
            continue;
        }
        let (x, h) = sweep(u);
        let long = 0.47 - 0.037 * i as f32;
        for sign in [-1., 1.] {
            if (i == 4 && sign > 0.) || (side > 0. && i == 1 && sign < 0.) {
                continue;
            }
            let frond = |v: f32, d: f32| {
                at(
                    x - v * long,
                    h - 0.055 * v + sign * (0.1 + 0.046 * (1. - u)) * (v * 2.52).sin(),
                    d,
                )
            };
            trim(mb, 14, 10, 0x367a72, GILT, |v| {
                (frond(v, 0.023), 0.005 + 0.042 * (PI * v).sin())
            });
            trim(mb, 13, 7, 0xe1aa65, GILT, |v| {
                (frond(v, 0.026 + 0.04 * (PI * v).sin()), 0.013 - 0.009 * v)
            });
        }
    }
    // The volute rolls back into the trail of feathers.
    trim(mb, 36, 8, 0xe3a355, GILT, |t| {
        let a = TAU * 1.3 * t;
        let radius = 0.174 - 0.158 * t;
        (
            at(
                4.11 - radius * a.sin(),
                0.66 - 0.632 * radius * a.cos(),
                0.027,
            ),
            0.021 - 0.011 * t,
        )
    });
    trim(mb, 15, 10, 0xcf9255, GILT, |t| {
        let (x, h) = sweep(1.);
        let from = at(x, h, 0.029);
        let to = Vec3::new(5.94, 0.96, 0.092 * side);
        (
            from.lerp(to, t) - Vec3::Y * (0.036 * (t * PI).sin()),
            0.041 - 0.017 * t,
        )
    });
}

fn spar(mb: &mut Mb) {
    let base = Vec3::new(4.25, 0.814, 0.);
    let tip = Vec3::new(7.10, 2., 0.);
    let axis = (tip - base).normalize();
    let up = Vec3::Z.cross(axis);
    let radius = |t: f32| lerp(0.122, 0.059, t);
    trim(mb, 34, 14, 0x905137, OAK, |u| {
        (
            base.lerp(tip, u),
            radius(u) * (1. + 0.024 * (31.0 * u).cos()),
        )
    });
    for u in [0.21, 0.486, 0.613, 0.874, 0.954] {
        let p = base.lerp(tip, u);
        let d = if u < 0.7 { 0.038 } else { 0.026 };
        let r = radius(u);
        trim(mb, 6, 16, 0xca9856, GILT, |v| {
            (
                p + axis * (d * (2. * v - 1.)),
                r + 0.005 + 0.014 * (v * PI).sin(),
            )
        });
    }
    // A binding of tarred cord wraps around the spar at the stem head.
    for (u, turns) in [(0.525, 7), (0.914, 4)] {
        trim(mb, turns * 18, 6, 0x927559, HEMP, |v| {
            let a = TAU * turns as f32 * v;
            let t = u + 0.0078 * turns as f32 * v;
            (
                base.lerp(tip, t) + (up * a.cos() + Vec3::Z * a.sin()) * (radius(t) + 0.007),
                0.013,
            )
        });
    }
    for side in [-1., 1.] {
        let p = base.lerp(tip, 0.945) + Vec3::Z * (0.05 * side);
        let foot = Vec3::new(6.472, 0.68, 0.048 * side);
        run(mb, foot, p, [0.014, 0.014], 0x705648, HEMP);
        let eye = skin(4.66, 0.925, side) + Vec3::Z * (0.048 * side);
        let outer = base.lerp(tip, 0.874) + Vec3::Z * (0.071 * side);
        let state = if side > 0. { 0.035 } else { 0.194 };
        trim(mb, 18, 7, 0x6b4e42, HEMP, |u| {
            (
                eye.lerp(outer, u) - Vec3::Y * (state * (PI * u).sin()),
                0.018,
            )
        });
        run(
            mb,
            eye - Vec3::Z * (0.083 * side),
            eye + Vec3::Z * (0.029 * side),
            [0.072, 0.049],
            0xb77c48,
            GILT,
        );
    }
    // A weathered, split end beyond the last intact ferrule.
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let offset = up * a.cos() + Vec3::Z * a.sin();
        let delta = 0.06 + 0.048 * (a * 3.0).sin();
        run(
            mb,
            tip - axis * 0.068 + offset * 0.032,
            tip + axis * delta + offset * 0.064,
            [0.021, 0.002],
            0xbe8452,
            OAK,
        );
    }
}

pub(super) fn build(mb: &mut Mb) {
    // Knee of the head and the aged false stem set below the bowsprit.
    let knee = |u: f32| Vec3::new(5.734 + 0.737 * u * u, -0.211 + 0.878 * u, 0.);
    trim(mb, 29, 14, 0x603326, OAK, |u| {
        (knee(u), 0.101 + 0.037 * (u * PI).sin())
    });
    run(
        mb,
        Vec3::new(5.736, -0.237, 0.),
        Vec3::new(5.788, 1.447, 0.),
        [0.104, 0.125],
        0x76432e,
        OAK,
    );
    for side in [-1., 1.] {
        trim(mb, 27, 9, 0xd8a862, GILT, |u| {
            (
                knee(u) + Vec3::Z * (side * (0.097 + 0.037 * (u * PI).sin())),
                0.023,
            )
        });
        cheeks(mb, side);
    }
    crescent(mb);
    spar(mb);
}
