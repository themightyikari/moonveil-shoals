//! Fresh crosscuts, grounded sections and tied bundles. Pickup emblems are
//! depth-tested geometry so distant wood never shines through a ridge.
use super::*;

fn kerf(m: &mut Mesh, s: Segment) {
    let axis = (s.b - s.a).normalize_or(Vec3::Z);
    let side = axis.cross(Y).normalize_or(Vec3::X);
    let up = side.cross(axis).normalize_or(Y);
    let origin = s.mid();
    let r = s.r;
    for sign in [-1., 1.] {
        let first = m.vtx.len() as u32;
        for j in 0..=18 {
            let theta = (j as f32 - 9.) * 0.159;
            let normal = up * theta.cos() + side * theta.sin();
            let pos = origin + normal * (r * 1.065);
            let amp = theta.cos() * (0.032 + 0.37 * r) * (1. + 0.13 * (theta * 14.).cos());
            for (along, h, col) in [
                (0., 0., vec3(0.115, 0.038, 0.014)),
                (0.23, 0.019, vec3(0.39, 0.155, 0.041)),
                (0.74, 0.049, vec3(0.90, 0.56, 0.17)),
                (0.93, 0.19, vec3(0.98, 0.76, 0.43)),
                (1.31, -0.23, vec3(0.36, 0.18, 0.08)),
            ] {
                let n = (normal - axis * (0.44 * sign)).normalize();
                m.v(
                    pos + axis * (along * amp * sign) + normal * (h * r),
                    n,
                    col,
                    4.,
                    1.,
                );
            }
        }
        for j in 0..18 {
            for k in 0..4 {
                let ix = first + j * 5 + k;
                m.quad(ix, ix + 1, ix + 6, ix + 5);
                m.quad(ix + 5, ix + 6, ix + 1, ix);
            }
        }
    }
}

fn round(m: &mut Mesh, mut s: Segment, i: usize, cut: Cut, bark: Vec3, detail: bool) {
    let intact = cut.hits_on(Part::Log(0)) + cut.hits_on(Part::Log(1)) == 0;
    let bounce = if intact { (cut.age / 0.44).min(1.) } else { 1. };
    let movement = Y * (0.24 * (bounce * 3.141593).sin().max(0.))
        + cut.dir().cross(Y) * if i == 0 { 0.24 } else { -0.24 } * (1. - bounce).powi(2);
    s.a += movement;
    s.b += movement;
    let axis = (s.b - s.a).normalize_or(Vec3::Z);
    let side = axis.cross(Y).normalize_or(Vec3::X);
    let up = side.cross(axis).normalize_or(Y);
    cylinder(
        m,
        s.a,
        s.b,
        s.r * 1.02,
        s.r * 0.89,
        bark,
        if detail { 19 } else { 9 },
        true,
    );
    if detail {
        // Torn cambium fibres curling over the break and radial heart checks.
        for (tip, n, r) in [(s.a, -axis, s.r), (s.b, axis, s.r * 0.89)] {
            for j in 0..10 {
                let a = j as f32 * 2.39996 + i as f32;
                let dir = side * a.cos() + up * a.sin();
                let root = tip + dir * r * 0.84;
                cylinder(
                    m,
                    root - n * 0.01,
                    root + n * (r * (0.21 + 0.14 * a.sin())) + dir * r * 0.074,
                    r * 0.069,
                    0.002,
                    vec3(0.64, 0.37, 0.14),
                    4,
                    false,
                );
                if j % 4 == 0 {
                    let at = tip + n * 0.003;
                    cylinder(
                        m,
                        at + dir * r * 0.36,
                        at + dir * r * 0.94,
                        r * 0.004,
                        r * 0.024,
                        vec3(0.19, 0.088, 0.024),
                        3,
                        false,
                    );
                }
            }
        }
        for j in 0..3 {
            let frac = 0.16 + 0.28 * j as f32;
            let theta = 1.17 * (j as f32 * 2.4 + i as f32).cos();
            let dir = up * theta.cos() + side * theta.sin();
            let p = s.a.lerp(s.b, frac);
            cylinder(
                m,
                p + dir * s.r * 0.72,
                p + dir * s.r * 1.43 + axis * s.r * 0.48,
                s.r * 0.23,
                s.r * 0.126,
                bark * 1.13,
                7,
                true,
            );
        }
    }
    if cut.hits_on(Part::Log(i)) == 1 {
        kerf(m, s)
    }
}

// A triangular bundle with two double turns of braided cord, end grain
// and a tied tail. The actual wood remains on the surface below its icon.
fn wood(m: &mut Mesh, p: Vec3, dir: Vec3, bark: Vec3, lift: f32) {
    let axis = dir.with_y(0.).normalize_or(Vec3::X);
    let side = axis.cross(Y);
    let r = 0.092;
    for (j, (across, high, len)) in [(-1., -0.28, 0.36), (1., -0.28, 0.39), (0., 1.38, 0.325)]
        .into_iter()
        .enumerate()
    {
        let a = p + side * across * r + Y * (high * r + lift * (0.76 + 0.23 * j as f32));
        cylinder(
            m,
            a - axis * len,
            a + axis * len,
            r,
            r * 0.94,
            bark * (1.05 + 0.18 * j as f32),
            10,
            true,
        );
    }
    for offset in [-0.205, 0.205] {
        let rope = vec3(0.86, 0.646, 0.298);
        let center = p + Y * (0.026 + lift) + axis * offset;
        for w in [-0.009, 0.009] {
            let point = |n: f32| {
                let theta = n * TAU / 15.;
                let ray = Y * theta.cos() + side * theta.sin();
                center + ray * (0.188 + 0.017 * (theta * 3.).cos() + lift * 0.13) + axis * w
            };
            for k in 0..15 {
                let b = k as f32;
                cylinder(
                    m,
                    point(b),
                    point(b + 1.),
                    0.013,
                    0.013,
                    if k % 2 == 0 { rope } else { rope * 0.83 },
                    4,
                    false,
                );
            }
        }
        let knot = center + Y * 0.202;
        cylinder(
            m,
            knot - axis * 0.035,
            knot + axis * 0.026,
            0.028,
            0.021,
            rope,
            6,
            false,
        );
        cylinder(
            m,
            knot,
            knot + axis * 0.052 + side * 0.12 - Y * 0.035,
            0.013,
            0.008,
            rope,
            5,
            false,
        );
    }
}

// Floating badge. Dark inner face, amber border, three small split-log
// ends and a downward tooth. Both diameter and emission are restrained.
fn icon(m: &mut Mesh, c: Camera, p: Vec3, phase: f32) {
    let d = c.eye.distance(p);
    if !(0.48..19.).contains(&d) {
        return;
    }
    let at = p + Y * (0.79 + 0.048 * (c.t * 2.5 + phase).sin());
    let n = (c.eye - at).normalize_or(Vec3::Z);
    let right = Y.cross(n).normalize_or(Vec3::X);
    let up = n.cross(right);
    let radius = (0.132 + 0.019 * d).min(0.243) * ((19. - d) / 4.).min(1.);
    let dark = vec3(0.031, 0.011, 0.004);
    let amber = vec3(0.87, 0.36, 0.056);
    let honey = vec3(0.95, 0.699, 0.25);
    let mut disk = |x: f32, y: f32, r: f32, offset: f32, col: Vec3, count: u32| {
        let center = at + radius * (right * x + up * y + n * offset);
        let ix = m.v(center, n, col, 8., 1.);
        for j in 0..count {
            let angle = TAU * j as f32 / count as f32;
            m.v(
                center + radius * r * (right * angle.sin() - up * angle.cos()),
                n,
                col,
                8.,
                1.,
            );
        }
        for j in 0..count {
            m.tri(ix, ix + 1 + j, ix + 1 + (j + 1) % count);
        }
    };
    disk(0., -0.99, 0.34, 0., amber, 3);
    disk(0., 0., 1., 0.025, amber, 8);
    disk(0., 0., 0.91, 0.05, dark, 8);
    for (x, y) in [(-0.303, -0.218), (0.303, -0.218), (0., 0.31)] {
        disk(x, y, 0.279, 0.08, honey, 10);
        disk(x, y, 0.172, 0.11, vec3(0.27, 0.084, 0.014), 8);
        disk(x, y, 0.081, 0.14, amber, 8);
    }
}
pub(super) fn draw(m: &mut Mesh, t: &Tree, cut: Cut, c: Camera, bark: Vec3) {
    if cut.whole() {
        if cut.hits_on(Part::Stem) == 1 {
            kerf(m, cut.stem(t))
        }
        return;
    }
    for i in 0..2 {
        if !cut.ready(i) {
            continue;
        }
        let section = cut.section(t, i);
        let distance = c.eye.distance(section.mid());
        if cut.hits_on(Part::Log(i)) < 2 {
            round(m, section, i, cut, bark, distance < 14.);
        } else {
            let p = cut.bundle(t, i);
            let axis = (section.b - section.a).normalize_or(cut.dir());
            let duration = if cut.harvest.wound.is_some_and(|pos| {
                pos.distance(section.mid()) < section.a.distance(section.b) * 0.58 + 0.17
            }) {
                cut.age
            } else {
                1.
            };
            let lift = (duration * (2.43 - 5.7 * duration)).max(0.);
            if distance < 27. {
                if distance < 10. {
                    wood(m, p, axis, bark, lift)
                } else {
                    cylinder(
                        m,
                        p - axis * 0.33,
                        p + axis * 0.33,
                        0.16,
                        0.15,
                        bark * 1.2,
                        8,
                        true,
                    )
                }
                icon(m, c, p, i as f32 * 2. + (t.id % 9) as f32);
            }
        }
    }
}
