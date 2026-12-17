use super::*;

fn feeder(a: &mut Art, p: Vec3, t: f32) {
    let shell = vec3(0.78, 0.19, 0.045);
    let leg = vec3(0.98, 0.4, 0.11);
    let p = p + vec3(0.028 * (t * 1.45).sin(), 0.012 * (t * 3.).cos(), 0.);
    a.bead(p, X, 0.155, 0.086, shell, 105.);
    for side in [-1., 1.] {
        let eye = p + vec3(0.058 * side, 0.072, -0.064);
        a.bead(eye, Y, 0.044, 0.017, leg, 105.);
        a.bead(eye + Y * 0.032, Y, 0.024, 0.026, OXIDE, METAL);
        for k in 0..4 {
            let j = k as f32;
            let w = 0.018 * (t * 3.7 + j * 2.3).cos();
            let q = p + vec3(side * 0.09, 0., 0.032 * j - 0.044);
            let b = q + vec3(side * (0.12 - 0.009 * j), 0.03 + w, 0.026 * j - 0.03);
            let end = b + vec3(side * 0.065, -0.128 - w, 0.041 * j - 0.04);
            a.rod(q, b, 0.013, shell, 105.);
            a.rod(b, end, 0.008, leg, 105.);
        }
        let u = 0.5 + 0.5 * (t * 3. + side).cos();
        let wrist = p + vec3(side * (0.235 - 0.144 * u), -0.086 + 0.1 * u, -0.123);
        a.rod(p + X * side * 0.107, wrist, 0.024, shell, 105.);
        a.bead(wrist, X, 0.062, 0.043, leg, 105.);
        for sign in [-1., 1.] {
            a.rod(
                wrist,
                wrist + vec3(-0.082 * side, sign * (0.006 + 0.018 * u), -0.014),
                0.012,
                shell,
                105.,
            );
        }
    }
}
fn droplets(a: &mut Art, p: Vec3, drift: Vec3, t: f32, h: f32) {
    for j in 0..6 {
        let v = (0.23 * t + j as f32 * 0.163).fract();
        let q = p + Y * h * v + drift * v + X * 0.042 * (v * 17. + t).sin();
        let r = 0.016 + 0.015 * (1. - v);
        a.bead(q, Y, r * 0.82, r, PEARL, LIT);
    }
}
fn valve(a: &mut Art, i: usize, state: Memory, t: f32) {
    let ok = state.bearing[i] == STOPS[i];
    let theta = (state.bearing[i] as f32 - STOPS[i] as f32) * TAU / 4.;
    let side = if i == 0 { -1. } else { 1. };
    let r = if i == 0 { 1.55 } else { 0.81 };
    let p = RING + Y * 0.12;
    let dye = if ok {
        PEARL
    } else {
        LAMP * (0.76 + 0.24 * (t * 5.).cos())
    };
    for x in [0., TAU * 0.5] {
        arc(
            a,
            p,
            false,
            theta + x + 0.19,
            theta + x + 2.95,
            r,
            0.102,
            OXIDE,
            METAL,
        );
        arc(
            a,
            p + Y * 0.089,
            false,
            theta + x + 0.19,
            theta + x + 2.95,
            r,
            0.024,
            dye,
            LIT,
        );
    }
    let handle = p + X * r * side;
    a.rod(handle, handle + Y * 0.37, 0.068, BRASS, METAL);
    a.hoop(handle + Y * 0.35, Y, 0.24, 0.035, BRASS, METAL);
    let dir = spoke(theta, false);
    a.rod(
        handle + Y * 0.34 - dir * 0.23,
        handle + Y * 0.34 + dir * 0.23,
        0.024,
        OXIDE,
        METAL,
    );
    a.bead(handle + Y * 0.35 + dir * 0.21, Y, 0.067, 0.062, dye, LIT);
    if !ok {
        droplets(a, handle + Y * 0.32, dir * 0.29, t, 0.95)
    }
}
fn supplies(a: &mut Art, i: usize) {
    let p = STOCK[i];
    if i == 2 {
        bundle(a.m, p + Y * 0.48, 0.67, 1.18);
        for j in 0..12 {
            let k = j as f32;
            a.hoop(
                p + Y * (0.04 + 0.029 * k),
                Y,
                0.38 + 0.08 * (k * 3.).cos(),
                0.033,
                CORD,
                35.,
            );
            if j % 2 == 0 {
                a.bead(
                    p + Y * 0.31 + spoke(k, false) * 0.34,
                    Y,
                    0.095,
                    0.08,
                    GLASS,
                    METAL,
                )
            }
        }
    } else {
        for j in 0..5 {
            let q = p + vec3(
                (j % 3) as f32 * 0.24 - 0.24 + if j > 2 { 0.12 } else { 0. },
                if j > 2 { 0.317 } else { 0.113 },
                0.,
            );
            let d = Z * (0.78 + 0.112 * (j as f32 * 5.).cos());
            a.rod(q - d, q + d, 0.114, WOOD, 34.);
            for s in [-1., 1.] {
                a.rod(q + d * s, q + d * s + Z * 0.014 * s, 0.095, CORD, 34.);
                a.hoop(q + d * s * 0.58, Z, 0.12, 0.014, CORD, 35.);
            }
        }
    }
}
pub(in crate::island) fn draw(m: &mut Mesh, c: Camera) {
    if !active() || c.eye.distance_squared(O) > 46. * 46. {
        return;
    }
    let s = memory();
    let t = c.t;
    if c.eye.distance_squared(MENDER) < 29. * 29. {
        borough::life::legacy_merchant(m, c, 4, MENDER, -X);
    }
    let mut a = Art { m, fine: false };
    if c.eye.distance_squared(START) < 19. * 19. {
        let p = START + Z * 1.11;
        if !s.open {
            for side in [-1., 1.] {
                let q = p + vec3(0.44 * side, -0.36, 0.);
                a.rod(p + vec3(side * 0.87, -0.48, 0.), q, 0.064, BRASS, METAL);
                a.bead(q, Y, 0.12, 0.079, LAMP, LIT);
            }
            a.rod(
                p + vec3(-0.45, -0.36, 0.),
                p + vec3(0.45, -0.36, 0.),
                0.031,
                OXIDE,
                METAL,
            );
            a.hoop(p - Y * 0.36, Z, 0.094, 0.021, LAMP, LIT);
        }
        feeder(
            &mut a,
            if s.open {
                p + X * 0.84 - Y * 0.51
            } else {
                p + vec3(0.21, -0.22, 0.13)
            },
            t,
        );
        for (z, h) in [
            (-13.13, 2.22),
            (-11.33, 4.54),
            (-10.18, 4.88),
            (-8.98, 4.56),
            (-6.52, 2.1),
            (-4.36, 4.05),
        ] {
            droplets(
                &mut a,
                at(-0.42, -4.78, z),
                Z * (if h > 4. { 0.14 } else { 1.27 }),
                t + z + 19.,
                h,
            );
        }
    }
    if c.eye.distance_squared(RING) < 18. * 18. {
        for i in 0..2 {
            valve(&mut a, i, s, t)
        }
        a.bead(
            RING + Y * 0.33,
            Y,
            0.156,
            0.237,
            if s.claimed { OXIDE } else { PEARL },
            if s.claimed { METAL } else { LIT },
        );
        if s.claimed {
            droplets(&mut a, RING + Y * 0.34, Vec3::ZERO, t, 4.86)
        }
    }
    if c.eye.distance_squared(MENDER) < 20. * 20. {
        for i in 0..3 {
            if s.loads & (1 << i) == 0 {
                supplies(&mut a, i)
            }
        }
        // Repair cloth, marked with the fork Neri recognises.
        let p = MENDER + vec3(-0.17, 0., -0.51);
        let dir = vec3(0., 0.27, 0.09);
        a.rod(p, p + Y * 1.24, 0.029, WOOD, 34.);
        a.sheet(
            [
                p + Y * 0.34,
                p + Y * 1.18,
                p + Y * 1.18 - Z * 0.59,
                p + Y * 0.34 - Z * 0.59,
            ],
            vec3(0.08, 0.37, 0.41),
            105.,
        );
        let joint = p + Y * 0.76 - Z * 0.295 - X * 0.017;
        a.rod(joint - Y * 0.28, joint, 0.015, CORD, 35.);
        for side in [-1., 1.] {
            a.rod(
                joint,
                joint + dir.with_z(dir.z * side * 1.85),
                0.016,
                LAMP,
                METAL,
            )
        }
    }
}
