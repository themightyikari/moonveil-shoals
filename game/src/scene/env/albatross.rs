//! A twin-engined civil flying boat and a wrecked weather station.
//! Geometry is authored in metres, nose +X, starboard wing +Z. Both
//! landmarks are permanent scenery, including their encrusted fittings.
use super::*;
use glam::{vec3 as v, Vec3 as V};
const X: V = V::X;
const Y: V = V::Y;
const Z: V = V::Z;
const GOLD: u32 = 0xe6b363;
const BRASS: u32 = 0xbf8e59;
const AGED: u32 = 0x88583b;
const OXIDE: u32 = 0x438676;
const BLACK: u32 = 0x21282b;
const IRON: u32 = 0x50575a;
const RUST: u32 = 0x9d5634;
const SCALE: u32 = 0xc48456;
const RED: u32 = 0xd44331;
const YELLOW: u32 = 0xffbc22;
const ORANGE: u32 = 0xf16226;
const MILK: u32 = 0xf2f0d8;
const ALLOY: u32 = 0xbcc8c9;
const STEEL: u32 = 0x7f9199;
const RIM: u32 = 0xdfe5e1;
const HEMP: u32 = 0xae926b;
const LIGHT: u32 = 0xffb734;
const GLASS: u32 = 0x284955;
const BLUE: u32 = 0x254658;
const LIME: u32 = 0xd6c498;
fn material(c: u32) -> f32 {
    match c {
        GOLD | BRASS | AGED | OXIDE => 20.,
        HEMP => 25.,
        LIME => 26.,
        BLACK | IRON | RUST | SCALE => 28.,
        LIGHT => 29.,
        GLASS => 19.,
        _ => 18.,
    }
}

fn wreck(m: &mut Mb, rng: &mut Rng) {
    let first = m.verts.len();
    for s in [-1., 1.] {
        cabin(m, rng, s);
        wing(m, rng, s, false);
        engine(m, rng, s);
    }
    tail(m);
    float(m);
    flight_deck(m);
    colonise(m, rng);
    let center = v(1.35, atoll_height(1.35, -179.51) - 0.123, -179.51);
    let heading = Quat::from_rotation_y(-0.762);
    let rot = heading * Quat::from_rotation_z(-0.046) * Quat::from_rotation_x(0.159);
    finish(m, first, center, rot);
    let broken = m.verts.len();
    wing(m, rng, 1., true);
    for _ in 0..33 {
        let p = airfoil(rng.range(0.17, 0.88), rng.range(5.42, 8.92), 1., true);
        colonies(m, rng, p, Y, 6);
    }
    finish(m, broken, center + Y * 0.083, heading);
    washed_ashore(m, rng, center, heading, rot);
}
fn weather(m: &mut Mb, first: usize) {
    let salt = hex(0x48676a);
    let patina = hex(0x67714a);
    for w in &mut m.verts[first..] {
        if w.col[3] != 18. {
            continue;
        }
        let [x, y, z] = w.pos;
        let grit = fbm2(1.87 * x + 0.84 * z, 1.94 * y - 1.58 * z, 3, 8047);
        let bed = smoothstep(-2.65, -5.52, y);
        let flake = fbm2(x * 8.52 - z * 5.82, y * 6.67 + z * 6.17, 3, 129);
        let layer = fbm2(x * 0.813 + z * 0.45, y * 0.62 - z * 0.771, 3, 984);
        let depth = if z < -170. { 0.12 } else { 0.048 };
        let aged = smoothstep(
            0.517,
            0.812,
            grit * 0.58 + flake * 0.22 + layer * 0.2 + bed * 0.158 + depth,
        );
        let tint = mix3(salt, patina, bed);
        for (a, b) in w.col[..3].iter_mut().zip(tint) {
            *a = lerp(*a, b, aged * 0.83) * (0.71 + 0.33 * grit + 0.10 * flake);
        }
    }
}
pub(super) fn build(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x4561_7374_7761_7264);
    let first = m.verts.len();
    wreck(m, &mut rng);
    weather_station(m, &mut rng);
    weather(m, first);
}

fn gauge(m: &mut Mb, p: V, d: V, r: f32, angle: f32) {
    let side = Y.cross(d);
    turn(
        m,
        p,
        d,
        &[
            (-0.156, r * 1.086, IRON),
            (-0.046, r * 1.09, BRASS),
            (0.022, r * 1.06, GOLD),
            (0.022, r * 0.94, IRON),
            (0.01, r * 0.92, BLACK),
        ],
        40,
    );
    drum(m, p - d * 0.042, p, r * 0.938, MILK);
    let dir = |a: f32| side * a.sin() + Y * a.cos();
    for j in 0..41 {
        let a = lerp(-2.33, 2.33, j as f32 / 40.);
        let c = if j >= 32 { RED } else { BLUE };
        let o = p + d * 0.008;
        let e = dir(a);
        let k = if j % 4 == 0 { 0.612 } else { 0.726 };
        wire(m, &[o + e * r * k, o + e * r * 0.875], r * 0.018, c);
        if j % 4 == 0 {
            bolt(m, o + e * r * 0.534, d, 0.026 * r, c);
        }
    }
    let n = dir(angle);
    let across = d.cross(n);
    let q = p + d * 0.028;
    face(
        m,
        [
            q + across * 0.012 - n * r * 0.26,
            q + across * 0.003 + n * r * 0.757,
            q - across * 0.003 + n * r * 0.757,
            q - across * 0.012 - n * r * 0.26,
        ],
        RED,
        1.,
    );
    bolt(m, q, d, r * 0.121, IRON);
    bolt(m, q + d * 0.021, d, r * 0.068, BRASS);
}
fn weather_station(m: &mut Mb, rng: &mut Rng) {
    let first = m.verts.len();
    let o = Y * 0.992;
    // A double-walled instrument float on a broken mooring. Its broad
    // orange collar has four reflective bands and separate webbing straps.
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (0.052, 0.48, BLACK),
            (0.053, 0.911, IRON),
            (0.074, 0.987, RUST),
            (0.178, 1.04, IRON),
            (0.223, 1.012, AGED),
            (0.394, 0.874, BLUE),
            (0.672, 0.928, BLUE),
            (0.745, 1.124, MILK),
            (0.997, 1.118, ORANGE),
            (1.16, 1.043, ORANGE),
            (1.281, 1.06, MILK),
            (1.383, 1.122, MILK),
            (1.419, 1.173, IRON),
            (1.47, 1.184, ALLOY),
            (1.51, 1.12, BLUE),
            (1.51, 0.01, BLUE),
        ],
        72,
    );
    for j in 0..4 {
        let a = TAU * j as f32 / 4. + 0.371;
        let point = |angle: f32, t: f32, r: f32| {
            o + bearing(angle) * (1.209 + r * t.cos()) + Y * r * t.sin()
        };
        for (lo, hi, c) in [(-0.206, 0.206, MILK), (0.206, PI * 0.5 - 0.206, ORANGE)] {
            for k in 0..4 {
                let u = PI * 0.5 * k as f32;
                loft(
                    m,
                    21,
                    10,
                    bearing(a + (lo + hi) * 0.5) * (u + 0.785).cos() + Y * (u + 0.785).sin(),
                    c,
                    |s, t| point(lerp(a + lo, a + hi, s), u + t * PI * 0.5, 0.337),
                );
            }
        }
        for t in [-0.21, 0.21] {
            curve(m, 28, 0.022, BLUE, |u| point(a + t, TAU * u, 0.348));
        }
        let d = bearing(a);
        let side = Y.cross(d);
        let p = o + d * 1.579;
        ring(m, p, side * 0.099, X.cross(Z) * 0.098, 0.032, BRASS);
        let next = a + PI / 2.;
        curve(m, 27, 0.039, HEMP, |t| {
            let u = lerp(a, next, t);
            o + bearing(u) * (1.579 + 0.031 * (t * PI).sin()) - Y * (t * PI).sin() * 0.221
        });
        for k in 0..4 {
            let n = bearing(a + 0.24 + k as f32 * 0.344);
            bolt(m, Y * 1.46 + n * 1.177, n, 0.034, IRON);
        }
    }
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (1.49, 0.849, AGED),
            (1.559, 0.851, RIM),
            (1.61, 0.756, MILK),
            (1.74, 0.751, MILK),
            (1.776, 0.744, ORANGE),
            (2.314, 0.744, ORANGE),
            (2.39, 0.762, MILK),
            (2.512, 0.761, MILK),
            (2.556, 0.817, IRON),
            (2.631, 0.818, ALLOY),
            (2.672, 0.77, BLUE),
            (2.673, 0.006, STEEL),
        ],
        64,
    );
    for (i, a) in [0.046f32, 0.847, 3.64].into_iter().enumerate() {
        let d = bearing(a);
        gauge(
            m,
            d * 0.815 + Y * 2.074,
            d,
            if i == 0 { 0.273 } else { 0.209 },
            if i == 1 { 1.22 } else { -0.567 },
        );
    }
    for i in 0..28 {
        let d = bearing(TAU * i as f32 / 28.);
        bolt(m, Y * 2.585 + d * 0.813, d, 0.031, BRASS);
        bolt(m, Y * 1.525 + d * 0.842, d, 0.023, IRON);
    }
    // Tripod with curved safety rail and diagonal bracing.
    for j in 0..6 {
        let a = j as f32 * TAU / 6. + 0.915;
        let d = bearing(a);
        let q = Y * 1.46 + d * 1.088;
        wire(m, &[q, q + Y * 0.86], 0.03, IRON);
        drum(m, q, q + Y * 0.124, 0.066, STEEL);
        if j != 5 {
            curve(m, 14, 0.033, ALLOY, |t| {
                Y * 2.32 + bearing(a + t * PI / 3.) * 1.088
            });
        }
        let next = bearing(a + PI / 3.);
        let low = Y * 2.659 + d * 0.664;
        let high = Y * 3.816 + d * 0.324;
        drum(m, low, low + Y * 0.087, 0.086, IRON);
        wire(
            m,
            &[low, high],
            0.039,
            if j % 2 == 0 { ORANGE } else { MILK },
        );
        wire(m, &[low, Y * 3.816 + next * 0.324], 0.019, STEEL);
    }
    for y in [2.974, 3.487] {
        let r = lerp(0.668, 0.325, (y - 2.659) / 1.157);
        ring(m, Y * y, X * r, Z * r, 0.023, ALLOY);
    }
    // Hanging cable and the pressure sensor's finned radiation shield.
    wire(
        m,
        &[
            v(0.422, 2.63, -0.125),
            v(0.422, 3.441, -0.125),
            v(1.021, 3.441, -0.125),
            v(1.021, 3.12, -0.125),
        ],
        0.029,
        HEMP,
    );
    for j in 0..7 {
        let p = v(1.021, 3.402 - j as f32 * 0.055, -0.125);
        turn(
            m,
            p,
            Y,
            &[
                (0., 0.166, MILK),
                (0.028, 0.146, RIM),
                (0.031, 0.024, STEEL),
            ],
            22,
        );
    }
    // Fresnel lens stack, protective cage and three-cup anemometer.
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (3.753, 0.393, IRON),
            (3.791, 0.417, BLUE),
            (3.87, 0.414, ALLOY),
            (3.903, 0.335, RED),
            (3.978, 0.287, BRASS),
            (4.052, 0.292, BLACK),
        ],
        48,
    );
    for k in 0..8 {
        let h = 4.025 + k as f32 * 0.054;
        turn(
            m,
            V::ZERO,
            Y,
            &[
                (h, 0.209, LIGHT),
                (h + 0.027, 0.251, LIGHT),
                (h + 0.055, 0.209, LIGHT),
            ],
            36,
        );
    }
    turn(
        m,
        V::ZERO,
        Y,
        &[
            (4.435, 0.307, BLACK),
            (4.478, 0.322, ORANGE),
            (4.527, 0.321, RED),
            (4.593, 0.216, ORANGE),
            (4.627, 0.128, BRASS),
            (4.636, 0.008, IRON),
        ],
        48,
    );
    for j in 0..8 {
        let d = bearing(j as f32 * TAU / 8.);
        wire(
            m,
            &[Y * 3.984 + d * 0.286, Y * 4.48 + d * 0.286],
            0.017,
            AGED,
        );
    }
    drum(m, Y * 4.597, Y * 4.926, 0.041, IRON);
    drum(m, Y * 4.829, Y * 4.962, 0.092, RIM);
    for k in 0..3 {
        let d = bearing(k as f32 * TAU / 3. + 0.921);
        let q = Y * 4.896 + d * 0.527;
        wire(m, &[Y * 4.896, q], 0.018, IRON);
        turn(
            m,
            q,
            d.cross(Y),
            &[
                (-0.142, 0.006, ORANGE),
                (-0.089, 0.117, ORANGE),
                (0., 0.149, MILK),
                (0.032, 0.151, MILK),
                (0.039, 0.135, IRON),
                (0., 0.126, BLUE),
                (-0.096, 0.007, BLACK),
            ],
            24,
        );
    }
    for _ in 0..43 {
        let a = rng.range(0., TAU);
        let d = bearing(a);
        let q = if rng.chance(0.54) {
            Y * 0.203 + d * 1.017
        } else {
            Y * 0.795 + d * 1.477
        };
        colonies(m, rng, q, d, 6);
    }
    let center = v(-4.5, atoll_height(-4.5, -161.8) - 0.123, -161.8);
    for a in [0.93, 1.35, 2.21, 3.63, 5.82, 6.16] {
        let d = bearing(a);
        colonies(m, rng, o + d * 1.431 + Y * 0.242, (d + Y).normalize(), 12);
        colonies(m, rng, d * 0.79 + Y * 2.586, d, 5);
    }
    for a in [0.37, 1.20, 2.47, 3.15, 4.55, 5.02] {
        let d = bearing(a);
        let side = Y.cross(d);
        let q = Y * 2.519 + d * 0.752;
        for j in 0..4 {
            let a = q + side * (j as f32 - 1.5) * 0.024;
            let b = a - Y * rng.range(0.075, 0.309);
            face(
                m,
                [
                    a - side * 0.018,
                    a + side * 0.018,
                    b + side * 0.003,
                    b - side * 0.003,
                ],
                RUST,
                0.83,
            );
        }
    }
    let rot = Quat::from_rotation_z(-0.084) * Quat::from_rotation_x(0.035);
    finish(m, first, center, rot);
    let start = center + rot * v(-0.13, 0.683, 1.17);
    let end = center + v(0.49, 0.197, 2.467);
    chain(m, start, end, 0.16, 12, 0.031);
    let base = center + v(0.603, 0.191, 2.742);
    drum(m, base - Y * 0.172, base + Y * 0.177, 0.423, RUST);
    ring(m, base + Y * 0.192, Z * 0.183, Y * 0.157, 0.047, IRON);
}

fn bearing(a: f32) -> V {
    X * a.sin() + Z * a.cos()
}
fn finish(m: &mut Mb, first: usize, at: V, rot: Quat) {
    for w in &mut m.verts[first..] {
        w.pos = (at + rot * V::from(w.pos)).to_array();
        w.nrm = (rot * V::from(w.nrm)).to_array();
    }
}
fn face(m: &mut Mb, q: [V; 4], c: u32, tone: f32) {
    let Some(n) = (q[2] - q[0]).cross(q[3] - q[1]).try_normalize() else {
        return;
    };
    let i = m.verts.len() as u32;
    for p in q {
        m.v(p, n, mul3(hex(c), tone), material(c), [0.; 4]);
    }
    m.quad(i, i + 1, i + 2, i + 3);
}
fn panel(m: &mut Mb, mut q: [V; 4], depth: V, c: u32, tone: f32) {
    if (q[1] - q[0]).cross(q[3] - q[0]).dot(depth) < 0. {
        q.reverse();
    }
    let back = q.map(|p| p - depth);
    face(m, q, c, tone);
    face(m, [back[3], back[2], back[1], back[0]], c, tone * 0.48);
    for j in 0..4 {
        let k = (j + 1) % 4;
        face(
            m,
            [q[k], q[j], back[j], back[k]],
            c,
            tone * [0.59, 0.84, 1.21, 0.74][j],
        );
    }
}
fn beam(m: &mut Mb, a: V, b: V, width: f32, thick: f32, c: u32) {
    let dir = (b - a).normalize();
    let across = dir
        .cross(if dir.y.abs() > 0.91 { Z } else { Y })
        .normalize()
        * (width * 0.5);
    let up = across.cross(dir).normalize() * thick;
    panel(
        m,
        [a - across, b - across, b + across, a + across].map(|p| p + up * 0.5),
        up,
        c,
        1.,
    );
}
fn wire(m: &mut Mb, p: &[V], r: f32, c: u32) {
    tube(
        m,
        p,
        &vec![r; p.len()],
        if r > 0.065 { 12 } else { 7 },
        &|t| mul3(hex(c), 0.83 + 0.16 * t),
        material(c),
        &|_| [0.; 4],
        true,
    );
}
fn curve(m: &mut Mb, n: usize, r: f32, c: u32, f: impl Fn(f32) -> V) {
    wire(
        m,
        &(0..=n).map(|j| f(j as f32 / n as f32)).collect::<Vec<_>>(),
        r,
        c,
    );
}
fn ring(m: &mut Mb, p: V, x: V, y: V, r: f32, c: u32) {
    let n = if x.length() > 0.5 {
        48
    } else if x.length() > 0.2 {
        28
    } else {
        16
    };
    curve(m, n, r, c, |t| {
        p + x * (t * TAU).cos() + y * (t * TAU).sin()
    });
}
fn line(m: &mut Mb, a: V, b: V, sag: f32, r: f32, c: u32) {
    curve(m, 19, r, c, |t| {
        a.lerp(b, t) - Y * (sag * 4. * t * (1. - t))
    });
}
// Revolved sections are specified from the foot to the crown in (height,
// radius, finish). Return the profile inwards to form real recessed collars.
fn turn(m: &mut Mb, origin: V, axis: V, profile: &[(f32, f32, u32)], steps: u32) {
    let x = axis.any_orthonormal_vector();
    let y = axis.cross(x);
    for (k, &(height, radius, c)) in profile.iter().enumerate() {
        let a = profile[k.saturating_sub(1)];
        let b = profile[(k + 1).min(profile.len() - 1)];
        let albedo = hex(c);
        for i in 0..steps {
            let theta = i as f32 * TAU / steps as f32;
            let radial = x * theta.cos() + y * theta.sin();
            let n = (radial * (b.0 - a.0) - axis * (b.1 - a.1))
                .try_normalize()
                .unwrap_or(radial);
            let pos = origin + axis * height + radial * radius;
            let wear = if steps > 14 && material(c) != 29. {
                0.91 + 0.14 * (12.1 * pos.x + 8. * pos.z + 2.3 * pos.y).sin()
                    + 0.09 * (31. * pos.z - 15.2 * pos.x).cos()
            } else {
                1.
            };
            let j = m.v(pos, n, mul3(albedo, wear), material(c), [0.; 4]);
            if k > 0 {
                let h = if i + 1 == steps { j + 1 - steps } else { j + 1 };
                m.quad(j - steps, h - steps, h, j);
            }
        }
    }
}
fn drum(m: &mut Mb, a: V, b: V, r: f32, c: u32) {
    let len = a.distance(b);
    let d = (len * 0.24).min(0.09 * r);
    turn(
        m,
        a,
        (b - a) / len,
        &[
            (0., 0.001, c),
            (0., 0.92 * r, c),
            (d, r, c),
            (len - d, r, c),
            (len, 0.92 * r, c),
            (len, 0.001, c),
        ],
        if r > 0.24 { 36 } else { 14 },
    );
}
fn bolt(m: &mut Mb, p: V, axis: V, r: f32, c: u32) {
    turn(
        m,
        p,
        axis,
        &[
            (-0.30 * r, r, c),
            (0.41 * r, r, c),
            (0.76 * r, r * 0.60, c),
            (r * 0.83, 0.0005, c),
        ],
        6,
    );
}
fn chain(m: &mut Mb, start: V, to: V, sag: f32, n: usize, r: f32) {
    let point = |t: f32| start.lerp(to, t) - Y * (sag * 4. * t * (1. - t));
    let mut last = Z;
    for i in 0..n {
        let a = point(i as f32 / n as f32);
        let b = point((i + 1) as f32 / n as f32);
        let d = (b - a).normalize();
        last = (last - d * d.dot(last)).try_normalize().unwrap_or(X);
        let side = if i % 2 == 0 { last } else { d.cross(last) };
        ring(
            m,
            (a + b) * 0.5,
            (b - a) * 0.52 + d * r,
            side * (2.9 * r),
            r,
            if i % 3 == 0 { RUST } else { IRON },
        );
    }
}
fn colonies(m: &mut Mb, rng: &mut Rng, p: V, n: V, count: usize) {
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    for _ in 0..count {
        let q = p + x * rng.sym() * 0.13 + y * rng.sym() * 0.11;
        let axis = (n + x * rng.sym() * 0.37 + y * rng.sym() * 0.38).normalize();
        let r = rng.range(0.017, 0.046);
        let h = r * rng.range(0.6, 1.55);
        let c = if rng.chance(0.5) { OXIDE } else { AGED };
        turn(
            m,
            q,
            axis,
            &[
                (-r * 0.8, r, c),
                (0., r, c),
                (h * 0.85, r * 0.71, LIME),
                (h, r * 0.58, LIME),
                (h * 0.9, r * 0.34, BLACK),
                (0., 0.001, BLACK),
            ],
            6,
        );
    }
}
// A regular, smoothed skin with normals from the actual deformed surface.
// The centre orientation determines the winding of the entire patch so a
// section can roll through a leading edge without flipping its normals.
fn loft(m: &mut Mb, nx: u32, ny: u32, hint: V, c: u32, f: impl Fn(f32, f32) -> V) {
    let at = |i: u32, j: u32| f(i as f32 / nx as f32, j as f32 / ny as f32);
    let first = m.verts.len() as u32;
    let a = nx / 2;
    let b = ny / 2;
    let flip = (at(a + 1, b) - at(a, b))
        .cross(at(a, b + 1) - at(a, b))
        .dot(hint)
        < 0.;
    for j in 0..=ny {
        for i in 0..=nx {
            let p = at(i, j);
            let x = at((i + 1).min(nx), j) - at(i.saturating_sub(1), j);
            let y = at(i, (j + 1).min(ny)) - at(i, j.saturating_sub(1));
            let n = (x.cross(y) * if flip { -1. } else { 1. })
                .try_normalize()
                .unwrap_or(hint);
            m.v(p, n, hex(c), material(c), [0.; 4]);
            if i > 0 && j > 0 {
                let k = first + i - 1 + (j - 1) * (nx + 1);
                if flip {
                    m.quad(k, k + nx + 1, k + nx + 2, k + 1);
                } else {
                    m.quad(k, k + 1, k + nx + 2, k + nx + 1);
                }
            }
        }
    }
}

// Longitudinal stations carry keel height, chine, crown and beam. The
// rearmost sections lift up out of the water behind the transverse step.
const TAIL: f32 = -8.3;
const BOW: f32 = 6.56;
fn station(x: f32) -> [f32; 4] {
    const RIBS: [(f32, [f32; 4]); 18] = [
        (TAIL, [2.171, 2.18, 2.24, 0.026]),
        (-7.9, [2.025, 2.17, 2.424, 0.241]),
        (-7.1, [1.799, 2.10, 2.485, 0.346]),
        (-6.1, [1.501, 1.957, 2.555, 0.472]),
        (-4.7, [1.13, 1.687, 2.653, 0.664]),
        (-3.6, [0.76, 1.412, 2.722, 0.864]),
        (-2.8, [0.512, 1.19, 2.762, 1.023]),
        (-1.67, [0.221, 0.96, 2.776, 1.119]),
        (-0.93, [0.024, 0.818, 2.794, 1.144]),
        (0., [0., 0.708, 2.799, 1.183]),
        (1.41, [0.05, 0.701, 2.74, 1.17]),
        (2.48, [0.168, 0.769, 2.334, 1.133]),
        (3.82, [0.374, 0.921, 2.117, 1.041]),
        (4.71, [0.612, 1.081, 2.071, 0.927]),
        (5.6, [0.979, 1.289, 2.046, 0.716]),
        (6.15, [1.31, 1.492, 1.991, 0.494]),
        (6.49, [1.558, 1.66, 1.821, 0.211]),
        (BOW, [1.679, 1.71, 1.739, 0.014]),
    ];
    let x = x.clamp(TAIL, BOW);
    let k = RIBS[1..].partition_point(|e| e.0 < x);
    let (a, p) = RIBS[k];
    let (b, q) = RIBS[k + 1];
    let (u, lo) = RIBS[k.saturating_sub(1)];
    let (w, hi) = RIBS[(k + 2).min(RIBS.len() - 1)];
    let t = (x - a) / (b - a);
    let mut out = [0.; 4];
    for i in 0..4 {
        let da = (q[i] - lo[i]) * (b - a) / (b - u);
        let db = (hi[i] - p[i]) * (b - a) / (w - a);
        out[i] = lerp(p[i], q[i], t * t * (3. - 2. * t)) + t * (1. - t) * ((1. - t) * da - t * db);
    }
    out
}
fn skin(x: f32, t: f32, s: f32) -> V {
    let [base, chine, top, w] = station(x);
    let (height, beam) = if t < 0.27 {
        let k = t / 0.27;
        let step = 0.30 * smoothstep(-2.1, -0.87, x) * smoothstep(-0.796, -0.812, x);
        (lerp(base + step, chine, k.powf(1.16)), 0.991 * k)
    } else {
        let k = (t - 0.27) / 0.73;
        let r = if k <= 0.47 {
            0.991 + 0.013 * (k * PI / 0.71).sin()
        } else {
            (1. - ((k - 0.47) / 0.53).powi(2)).max(0.).sqrt()
        };
        (lerp(chine, top, k), r)
    };
    v(x, height, s * w * beam)
}
fn skin_normal(x: f32, t: f32, s: f32) -> V {
    let dx = skin((x + 0.01).min(BOW), t, s) - skin((x - 0.01).max(TAIL), t, s);
    let dh = skin(x, (t + 0.003).min(1.), s) - skin(x, (t - 0.003).max(0.), s);
    dx.cross(dh).normalize() * s
}
fn porthole(m: &mut Mb, p: V, d: V, r: f32) {
    let bezel = [
        (-0.58, 0.99, STEEL),
        (-0.041, 1.024, ALLOY),
        (0.047, 1., RIM),
        (0.089, 0.84, RIM),
        (0.082, 0.819, IRON),
        (0.039, 0.77, BLACK),
        (0.017, 0.766, BLACK),
    ]
    .map(|(h, b, c)| (r * h, r * b, c));
    turn(m, p, d, &bezel, 36);
    let pane = [
        (0., 0.79),
        (0.063, 0.72),
        (0.113, 0.53),
        (0.151, 0.24),
        (0.157, 0.001),
    ]
    .map(|(h, b)| (h * r, b * r, GLASS));
    turn(m, p, d, &pane, 36);
    let a = d.any_orthonormal_vector();
    let b = d.cross(a);
    for i in 0..8 {
        let t = TAU * i as f32 / 8.;
        bolt(
            m,
            p + (a * t.sin() + b * t.cos()) * r * 0.917 + d * r * 0.077,
            d,
            r * 0.044,
            STEEL,
        );
    }
}
fn cabin(m: &mut Mb, rng: &mut Rng, s: f32) {
    // A sweep of butter-yellow above the faded red waterline. Each stripe
    // is a section of the hull so it remains flush at the nose and tail.
    for (a, b, n, c) in [
        (0., 0.27, 10, STEEL),
        (0.27, 0.318, 2, RED),
        (0.318, 0.336, 2, MILK),
        (0.336, 0.398, 3, ALLOY),
        (0.398, 0.419, 2, BLUE),
        (0.419, 0.468, 3, YELLOW),
        (0.468, 0.49, 2, MILK),
        (0.49, 0.756, 10, ALLOY),
        (0.756, 0.81, 4, RED),
        (0.81, 0.852, 4, MILK),
        (0.852, 1., 16, ALLOY),
    ] {
        loft(m, 224, n, Z * s, c, |u, t| {
            skin(lerp(TAIL, BOW, u), lerp(a, b, t), s)
        });
    }
    curve(m, 148, 0.042, STEEL, |u| skin(lerp(TAIL, BOW, u), 0.27, s));
    curve(m, 102, 0.019, RIM, |u| skin(lerp(-7.22, 5.82, u), 0.332, s));
    // Small overlapping plates and the second row of rivets along the chine.
    for i in 0..22 {
        let x = -7.86 + i as f32 * 0.64;
        curve(m, 21, 0.0083, STEEL, |t| skin(x, 0.30 + 0.685 * t, s));
        for j in 0..13 {
            let t = 0.32 + 0.045 * j as f32;
            if t > 0.48 && t < 0.75 && (-3.6..2.51).contains(&x) {
                continue;
            }
            let a = x - 0.039;
            let n = skin_normal(a, t, s);
            bolt(m, skin(a, t, s) + n * 0.003, n, 0.013, STEEL);
        }
    }
    for j in 0..84 {
        let x = lerp(-7.9, 5.99, j as f32 / 83.);
        let n = skin_normal(x, 0.37, s);
        bolt(m, skin(x, 0.37, s), n, 0.018, RIM);
    }
    for x in [-3.34, -2.52, -1.611, -0.792, 0.027, 0.846, 1.665] {
        let n = skin_normal(x, 0.618, s);
        porthole(
            m,
            skin(x, 0.618, s) + n * 0.036,
            n,
            if x < -3. { 0.166 } else { 0.225 },
        );
    }
    // Rounded aft hatch including a recessed rubber gasket, latch and tread.
    let contour = |t: f32| {
        let a = t * TAU;
        let u = a.cos().signum() * a.cos().abs().powf(0.37);
        let v = a.sin().signum() * a.sin().abs().powf(0.37);
        skin(-2.52 + u * 0.412, 0.59 + 0.254 * v, s) + Z * s * 0.019
    };
    curve(m, 84, 0.017, BLACK, contour);
    curve(m, 84, 0.009, RIM, |t| contour(t) + Z * s * 0.012);
    for h in [0.401, 0.71] {
        let p = skin(-2.906, h, s) + Z * s * 0.041;
        drum(m, p - Y * 0.081, p + Y * 0.081, 0.044, AGED);
    }
    let latch = skin(-2.208, 0.525, s) + Z * s * 0.023;
    drum(m, latch, latch + Z * s * 0.061, 0.061, IRON);
    wire(
        m,
        &[latch + Z * s * 0.05, latch + Z * s * 0.059 - X * 0.148],
        0.023,
        RIM,
    );
    for h in [0.285, 0.211] {
        let a = skin(-2.73, h, s);
        let b = skin(-2.29, h, s);
        wire(
            m,
            &[a, a + Z * s * 0.172, b + Z * s * 0.172, b],
            0.027,
            IRON,
        );
    }
    for _ in 0..32 {
        let x = rng.range(-6.8, 5.53);
        let t = rng.range(0.22, 0.381);
        let p = skin(x, t, s);
        colonies(m, rng, p, skin_normal(x, t, s), 6);
    }
}

fn flight_deck(m: &mut Mb) {
    for s in [-1., 1.] {
        // The windscreen wraps from flat quarter lights to a dividing bar
        // on the centreline. Narrow recesses catch the reflection at the seals.
        let sill = [
            v(1.48, 2.12, 0.998 * s),
            v(2.14, 2.04, 1.026 * s),
            v(2.925, 1.981, 1.048 * s),
            v(3.794, 1.91, 1.01 * s),
            v(4.407, 1.992, 0.68 * s),
            v(4.673, 2.034, 0.),
        ];
        let crown = [
            v(1.46, 2.681, 0.421 * s),
            v(2.133, 2.906, 0.685 * s),
            v(2.94, 2.941, 0.769 * s),
            v(3.663, 2.89, 0.717 * s),
            v(3.987, 2.869, 0.508 * s),
            v(4.053, 2.874, 0.),
        ];
        let top = [
            v(1.404, 2.744, 0.),
            v(2.13, 3.013, 0.),
            v(2.94, 3.08, 0.),
            v(3.654, 3.042, 0.),
            v(3.975, 2.985, 0.),
            v(4.053, 2.874, 0.),
        ];
        for i in 0..5 {
            let (a, b, c, d) = (sill[i], sill[i + 1], crown[i + 1], crown[i]);
            let normal = (b - a).cross(d - a).normalize() * s;
            let light = |u: f32, t: f32| a.lerp(b, u).lerp(d.lerp(c, u), t);
            if i == 2 && s > 0. {
                smashed(m, normal, light);
            } else {
                loft(m, 10, 8, normal, if i == 0 { ALLOY } else { GLASS }, light);
            }
            for (p, q) in [(a, b), (b, c), (c, d), (d, a)] {
                wire(m, &[p, q], 0.047, BLACK);
                wire(
                    m,
                    &[p + normal * 0.016, q + normal * 0.016],
                    0.036,
                    if i > 2 { RIM } else { ALLOY },
                );
            }
            let top_a = top[i];
            let top_b = top[i + 1];
            let roof = |u: f32, t: f32| {
                d.lerp(c, u).lerp(top_a.lerp(top_b, u), t)
                    + Y * (0.035 * (1. - u * t) * t * (1. - t))
            };
            loft(m, 10, 6, Y, MILK, roof);
            // Coaming beneath the front panes tapers into the boat's bow.
            let strip = |p: V| v(p.x - 0.08, p.y - 0.23, p.z * 0.887);
            panel(m, [a, b, strip(b), strip(a)], normal * 0.071, RED, 1.);
            if i >= 3 {
                let o = light(0.21, 0.12) + normal * 0.044;
                let tip = light(0.64, 0.622) + normal * 0.044;
                bolt(m, o, normal, 0.047, BLACK);
                wire(m, &[o, tip], 0.016, IRON);
                wire(
                    m,
                    &[
                        light(0.38, 0.425) + normal * 0.032,
                        light(0.883, 0.824) + normal * 0.032,
                    ],
                    0.019,
                    BLACK,
                );
            }
            if i == 2 {
                wire(
                    m,
                    &[
                        light(0.812, 0.) + normal * 0.017,
                        light(0.727, 1.) + normal * 0.017,
                    ],
                    0.024,
                    STEEL,
                );
            }
        }
        let bow = skin(5.805, 0.523, s);
        let n = skin_normal(5.805, 0.523, s);
        porthole(m, bow + n * 0.019, n, 0.147);
        let p = v(5.028, 2.119, 0.313 * s);
        for i in 0..3 {
            let q = p - X * (i as f32 * 0.14);
            wire(
                m,
                &[
                    q - Y * 0.20,
                    q - X * 0.041,
                    q - X * 0.041 + Z * s * 0.122,
                    q - Y * 0.201 + Z * s * 0.122,
                ],
                0.022,
                IRON,
            );
        }
        let q = v(5.52, 2.04, 0.244 * s);
        drum(m, q - Y * 0.137, q + Y * 0.077, 0.059, STEEL);
        wire(
            m,
            &[q + Y * 0.078 - X * 0.102, q + Y * 0.078 + X * 0.102],
            0.022,
            RIM,
        );
    }
    curve(m, 66, 0.054, IRON, |t| skin(lerp(-0.76, BOW, t), 0., 0.));
    wire(
        m,
        &[v(6.49, 1.49, 0.), v(6.586, 1.69, 0.), v(6.526, 1.827, 0.)],
        0.074,
        IRON,
    );
    ring(m, v(6.605, 1.536, 0.), X * 0.135, Y * 0.139, 0.037, AGED);
    drum(m, v(5.919, 1.989, 0.), v(5.919, 2.088, 0.), 0.153, IRON);
    drum(m, v(5.919, 2.087, 0.), v(5.919, 2.111, 0.), 0.113, BRASS);
}

// Section through a tapered cambered airfoil. A narrow round leading edge
// grows into a broad shoulder, then tapers almost to a knife edge at the flap.
fn foil(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    (0.2969 * t.sqrt() - 0.1260 * t - 0.3516 * t * t + 0.2843 * t.powi(3) - 0.1015 * t.powi(4)) * 5.
}
fn fin(t: f32, h: f32, s: f32) -> V {
    let leading = -4.953 - 1.05 * h - 0.69 * smoothstep(0.64, 1., h);
    let trailing = -8.13 - 0.28 * h + 0.187 * h.powi(5);
    let x = lerp(leading, trailing, t);
    let y = 2.18 + 3.01 * h + 0.156 * (t * PI).sin() * h - 0.21 * t * t * h;
    v(x, y, foil(t) * 0.526 * s * (1. - 0.55 * h))
}
fn tail(m: &mut Mb) {
    for s in [-1., 1.] {
        for (a, b, c) in [
            (0., 0.45, ALLOY),
            (0.45, 0.49, MILK),
            (0.49, 0.84, RED),
            (0.84, 0.893, MILK),
            (0.893, 1., YELLOW),
        ] {
            loft(m, 37, 9, Z * s, c, |t, h| fin(t, lerp(a, b, h), s));
        }
        for i in 1..10 {
            curve(m, 25, 0.0086, STEEL, |t| fin(t, i as f32 * 0.098, s));
        }
        curve(m, 24, 0.021, IRON, |u| fin(0.717, u, s));
        for h in [0.227, 0.401, 0.709, 0.918] {
            wire(m, &[fin(0.684, h, s), fin(0.751, h, s)], 0.026, ALLOY);
        }
        // A gull in flight on the scarlet stripe.
        let p = |a: f32, h: f32| fin(a, h, s) + Z * s * 0.015;
        for side in [-1., 1.] {
            loft(m, 15, 2, Z * s, MILK, |u, t| {
                let rise = 0.597 + 0.115 * (u * 2.14).sin();
                p(
                    0.384 + side * 0.242 * u,
                    rise + (t - 0.5) * (0.081 - 0.073 * u),
                )
            });
        }
        let stabilizer = |t: f32, h: f32, up: f32| {
            let lead = -5.38 - h * 0.914;
            let chord = 2.31 - 0.77 * h - 0.302 * h.powi(6);
            v(
                lead - chord * t,
                2.623 + 0.185 * h + up * 0.31 * foil(t),
                s * h * 2.74,
            )
        };
        for up in [-1., 1.] {
            for (a, b, c) in [(0., 0.744, ALLOY), (0.744, 0.791, RED), (0.791, 1., YELLOW)] {
                loft(m, 23, 11, Y * up, c, |t, h| {
                    stabilizer(t, lerp(a, b, h), up)
                });
            }
            curve(m, 22, 0.021, IRON, |u| stabilizer(0.744, u, up));
            for i in 1..10 {
                curve(m, 14, 0.008, STEEL, |t| stabilizer(t, i as f32 / 10., up));
            }
        }
        loft(m, 20, 2, Z * s, YELLOW, |t, u| {
            stabilizer(t, 1., 2. * u - 1.)
        });
        wire(
            m,
            &[v(-6.66, 1.99, s * 0.299), stabilizer(0.314, 0.748, -1.)],
            0.033,
            STEEL,
        );
    }
    loft(m, 37, 3, Y, YELLOW, |t, u| fin(t, 1., 2. * u - 1.));
    let pin = fin(0.324, 1., 0.);
    wire(m, &[pin, pin + Y * 0.167], 0.038, IRON);
    let mast = v(0.585, 4.021, 0.);
    wire(m, &[mast - Y * 1.203, mast], 0.032, STEEL);
    line(m, pin + Y * 0.158, mast, 0.42, 0.012, IRON);
}

fn airfoil(t: f32, z: f32, up: f32, broken: bool) -> V {
    let d = z.abs() / 9.04;
    let lead = 2.171 - 0.481 * d - 0.192 * d.powi(5);
    let chord = 3.591 - 1.073 * d - 0.588 * d.powi(7);
    let thick = up * chord * 0.146 * foil(t);
    let camber = 0.064 * (t * PI).sin();
    if broken {
        v(
            lead - chord * t - 1.426,
            0.094 + 0.183 * (1. - d) + camber + thick + 0.081 * t,
            z,
        )
    } else {
        v(lead - chord * t, 2.922 + 0.339 * d + camber + thick, z)
    }
}
fn wing(m: &mut Mb, rng: &mut Rng, s: f32, broken: bool) {
    let edge = if broken { 5.07 } else { 4.26 };
    let cut = |t: f32| {
        edge + 0.11 * (t * 37.).sin() + 0.071 * (t * 71. + 0.37).cos() + 0.039 * (t * 49.).cos()
    };
    let wing = |t: f32, q: f32, up: f32| {
        let z = if broken {
            lerp(edge, 9.04, q) + (cut(t) - edge) * smoothstep(0.145, 0., q)
        } else if s > 0. {
            edge * q + (cut(t) - edge) * smoothstep(0.864, 1., q)
        } else {
            -9.04 * q
        };
        airfoil(t, z, up, broken)
    };
    for up in [-1., 1.] {
        for (a, b, c) in [
            (0., 0.052, YELLOW),
            (0.052, 0.074, RED),
            (0.074, 0.78, ALLOY),
            (0.78, 1., STEEL),
        ] {
            let n = if c == ALLOY { 31 } else { 11 };
            if c == ALLOY && !broken && up > 0. && s > 0. {
                for (t0, t1, h0, h1) in [
                    (a, b, 0., 0.701),
                    (a, 0.253, 0.701, 1.),
                    (0.679, b, 0.701, 1.),
                ] {
                    loft(m, n, 36, Y, c, |t, h| {
                        wing(lerp(t0, t1, t), lerp(h0, h1, h), up)
                    });
                }
                for i in 0..3 {
                    let q = 0.702 + 0.112 * i as f32;
                    curve(m, 17, 0.027, RUST, |u| {
                        wing(lerp(0.224, 0.724, u), q, 0.719)
                    });
                    for j in 0..5 {
                        let t = 0.246 + 0.086 * j as f32;
                        wire(
                            m,
                            &[
                                wing(t, q, 0.76),
                                wing(t + 0.046, q, -0.92),
                                wing(t + 0.086, q, 0.72),
                            ],
                            0.014,
                            IRON,
                        );
                    }
                }
                for (t, dir) in [(0.253, 1.), (0.679, -1.)] {
                    for j in 0..11 {
                        let h = 0.701 + 0.027 * j as f32;
                        let u = wing(t, h, 1.);
                        let q = wing(t, h + 0.027, 1.);
                        let torn =
                            -X * dir * rng.range(0.057, 0.274) + Y * rng.range(-0.093, 0.153);
                        panel(
                            m,
                            [u, q, q + torn, u + torn * 0.41],
                            Y * 0.018,
                            if j % 3 == 0 { AGED } else { STEEL },
                            0.72,
                        );
                    }
                }
            } else {
                loft(m, n, 50, Y * up, c, |t, h| wing(lerp(a, b, t), h, up));
            }
        }
        curve(m, 48, 0.018, IRON, |h| wing(0.78, h, up));
        for j in 1..=10 {
            if !(s > 0. && !broken && up > 0. && j >= 8) {
                curve(m, 34, 0.0087, STEEL, |t| wing(t, j as f32 / 11., up));
            }
        }
        if s < 0. || broken {
            let offset = Y * up * 0.011;
            for (a, b, c) in [
                (7.13, 7.38, RED),
                (7.39, 7.6, MILK),
                (7.6, 8.92, YELLOW),
                (8.92, 9.04, RED),
            ] {
                loft(m, 35, 7, Y * up, c, |t, u| {
                    airfoil(t, lerp(a, b, u) * s, up, broken) + offset
                });
            }
            for i in 0..3 {
                let a = airfoil(0.772, (6.82 + i as f32 * 0.82) * s, up, broken);
                let b = airfoil(0.821, (6.82 + i as f32 * 0.82) * s, up, broken);
                wire(m, &[a + offset, b + offset], 0.022, IRON);
            }
        }
    }
    if broken || s < 0. {
        loft(m, 31, 4, Z * s, RED, |t, u| wing(t, 1., 2. * u - 1.));
    }
    if s > 0. {
        let w = if broken { 0. } else { 1. };
        let dir = if broken { -Z } else { Z };
        for i in 0..31 {
            let t = i as f32 / 31.;
            let u = (i + 1) as f32 / 31.;
            for top in [-1., 1.] {
                let a = wing(t, w, top);
                let b = wing(u, w, top);
                let rag = dir * rng.range(0.074, 0.331) + Y * top * rng.range(-0.072, 0.113);
                panel(
                    m,
                    [a, b, b + rag * 0.46, a + rag],
                    Y * top * 0.018,
                    if i % 3 == 0 { RUST } else { STEEL },
                    0.87,
                );
            }
        }
        for t in [0.143, 0.334, 0.516, 0.714] {
            let p = wing(t, w, 0.);
            beam(m, p + dir * 0.315, p - dir * 0.72, 0.091, 0.144, IRON);
        }
        if !broken {
            for j in 0..4 {
                let p = wing(0.221 + 0.122 * j as f32, 1., 0.);
                curve(m, 17, 0.018, if j % 2 == 0 { IRON } else { HEMP }, |t| {
                    p + Z * (0.474 * (t * 2.).sin()) + X * t * (0.37 * j as f32 - 0.46)
                        - Y * (t * t * (1.247 + j as f32 * 0.166))
                });
            }
        }
    }
    if !broken {
        for x in [-0.81, 1.18] {
            let q = airfoil(if x < 0. { 0.766 } else { 0.21 }, s * 3.26, -1., false);
            wire(m, &[skin(x, 0.301, s), q], 0.051, STEEL);
            drum(m, q - Y * 0.077, q + Y * 0.073, 0.092, IRON);
        }
    }
}
fn float(m: &mut Mb) {
    let q = v(0.053, 0.15, -7.283);
    turn(
        m,
        q,
        X,
        &[
            (-1.36, 0.016, RED),
            (-1.21, 0.148, ALLOY),
            (-0.763, 0.241, ALLOY),
            (0., 0.319, ALLOY),
            (0.619, 0.303, YELLOW),
            (1.04, 0.245, YELLOW),
            (1.317, 0.157, RED),
            (1.423, 0.008, RED),
        ],
        36,
    );
    for s in [-1., 1.] {
        for k in [-1., 1.] {
            wire(
                m,
                &[
                    q + X * 0.57 * s + Y * 0.161 + Z * k * 0.138,
                    airfoil(
                        if s > 0. { 0.216 } else { 0.751 },
                        -7.283 + k * 0.51,
                        -1.,
                        false,
                    ),
                ],
                0.043,
                ALLOY,
            );
        }
        line(
            m,
            q + X * 0.46 * s,
            airfoil(0.37, -6.187, -1., false),
            0.037,
            0.015,
            IRON,
        );
    }
}
fn engine(m: &mut Mb, rng: &mut Rng, s: f32) {
    let p = v(2.918, 3.104, s * 2.484);
    turn(
        m,
        p,
        X,
        &[
            (-3.61, 0.04, ALLOY),
            (-3.16, 0.223, ALLOY),
            (-2.55, 0.335, STEEL),
            (-1.31, 0.523, ALLOY),
            (-0.86, 0.614, STEEL),
            (-0.66, 0.661, YELLOW),
            (-0.56, 0.627, BLACK),
            (-0.55, 0.005, BLACK),
        ],
        48,
    );
    let radial = |a: f32| Y * a.cos() + Z * a.sin();
    // Rolled intake lip and overlapping cowl panels. Part of the nearer
    // cowling has peeled away, exposing the exhaust collector and pushrods.
    for i in 0..16 {
        let a = i as f32 * TAU / 16.;
        let b = a + TAU / 16. - 0.008;
        if s > 0. && (2..=5).contains(&i) {
            continue;
        }
        let profile = [
            (-0.731, 0.682, STEEL),
            (-0.574, 0.698, ALLOY),
            (-0.521, 0.689, RED),
            (-0.125, 0.696, YELLOW),
            (0.013, 0.689, YELLOW),
            (0.083, 0.634, MILK),
            (0.088, 0.588, RED),
            (0.049, 0.547, BLACK),
            (-0.061, 0.552, IRON),
        ];
        for pair in profile.windows(2) {
            let [(x0, r0, _), (x1, r1, c)] = [pair[0], pair[1]];
            let hint = (radial((a + b) * 0.5) * (x1 - x0) - X * (r1 - r0)).normalize();
            loft(m, 5, 2, hint, c, |u, t| {
                p + X * lerp(x0, x1, t) + radial(lerp(a, b, u)) * lerp(r0, r1, t)
            });
        }
        for x in [-0.599, -0.199] {
            bolt(
                m,
                p + radial(a + 0.051) * 0.693 + X * x,
                radial(a + 0.051),
                0.022,
                IRON,
            );
        }
    }
    ring(m, p - X * 0.357, Y * 0.569, Z * 0.569, 0.059, AGED);
    drum(m, p - X * 0.512, p - X * 0.031, 0.248, BLACK);
    for j in 0..9 {
        let a = TAU * j as f32 / 9.;
        let d = radial(a);
        let b = X.cross(d);
        let o = p - X * 0.189;
        let mut fins = vec![(0.202, 0.076, IRON)];
        for k in 0..7 {
            let h = 0.26 + k as f32 * 0.035;
            fins.extend([
                (h, 0.092, BLACK),
                (h + 0.007, 0.122, STEEL),
                (h + 0.022, 0.121, IRON),
            ]);
        }
        fins.extend([
            (0.516, 0.119, BLACK),
            (0.562, 0.074, IRON),
            (0.579, 0.001, BLACK),
        ]);
        turn(m, o, d, &fins, 13);
        for k in [-1., 1.] {
            let q = o + X * 0.128;
            wire(
                m,
                &[q + d * 0.154 + b * k * 0.024, q + d * 0.526 + b * k * 0.076],
                0.018,
                ALLOY,
            );
            bolt(m, q + d * 0.491 + b * k * 0.064, X, 0.024, BRASS);
        }
        wire(
            m,
            &[
                o + d * 0.486 - X * 0.031,
                o + d * 0.488 - X * 0.169,
                o + d * 0.553 - X * 0.201,
            ],
            0.043,
            AGED,
        );
    }
    turn(
        m,
        p,
        X,
        &[
            (-0.146, 0.249, STEEL),
            (0.02, 0.243, IRON),
            (0.092, 0.188, STEEL),
            (0.138, 0.118, ALLOY),
            (0.212, 0.109, IRON),
        ],
        32,
    );
    // Twisted, round-tipped aluminium blades. One tip is snapped, and a
    // second is bent aft. The two engines stopped at different angles.
    for j in 0..3 {
        let a = j as f32 * TAU / 3. + if s > 0. { 0.88 } else { 0.122 };
        let d = radial(a);
        let across = X.cross(d);
        let root = p + X * 0.242;
        drum(m, root + d * 0.062, root + d * 0.319, 0.069, STEEL);
        let blade = |t: f32, u: f32, face: f32| {
            let twist = 0.774 - 0.567 * t;
            let width = (0.051 + 0.067 * (t * PI * 0.85).sin()) * (1. - t.powi(16)).max(0.).sqrt();
            let bent = if j == 2 && s > 0. {
                0.76 * smoothstep(0.59, 1., t)
            } else {
                0.
            };
            root + d * (0.231 + 1.309 * t)
                + across * (u * width * twist.cos() - 0.057 * t * t)
                + X * (face * (1. - u * u) * 0.024 + u * width * twist.sin() - bent)
        };
        for side in [-1., 1.] {
            for (lo, hi, c) in [(0., 0.842, BLUE), (0.842, 0.883, MILK), (0.883, 1., YELLOW)] {
                if j == 0 && s > 0. && lo > 0. {
                    continue;
                }
                loft(m, 21, 7, X * side, c, |t, u| {
                    let t = if j == 0 && s > 0. {
                        t * (0.64 + 0.032 * (u * 28.).cos())
                    } else {
                        lerp(lo, hi, t)
                    };
                    blade(t, u * 2. - 1., side)
                });
            }
        }
    }
    turn(
        m,
        p,
        X,
        &[
            (0.135, 0.141, ALLOY),
            (0.26, 0.165, RED),
            (0.325, 0.158, RED),
            (0.423, 0.118, RED),
            (0.491, 0.063, MILK),
            (0.506, 0.001, MILK),
        ],
        36,
    );
    for _ in 0..8 {
        let d = radial(rng.range(2., 4.55));
        colonies(m, rng, p + d * 0.677 - X * 0.58, d, 6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flying_boat_and_weather_station_have_clear_shores() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 1214);
        eprintln!(
            "Albatross {} vertices {} triangles",
            m.verts.len(),
            m.idx.len() / 3
        );
        assert!(m.verts.len() < 500_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        let mut grounded = [false; 2];
        let mut high = [false; 2];
        for w in &m.verts {
            let p = V::from(w.pos);
            assert!(
                p.is_finite() && V::from(w.nrm).is_normalized(),
                "invalid normal {:?} at {p:?}",
                w.nrm
            );
            assert!(w.col.iter().all(|c| c.is_finite()));
            let i = usize::from(p.z > -169.);
            let (left, right, back, front) = if i == 0 {
                (-9., 12., -188., -171.)
            } else {
                (-7., -2., -166., -158.)
            };
            assert!(
                (left..=right).contains(&p.x) && (back..=front).contains(&p.z),
                "outside salvage zone {p:?}"
            );
            if !grounded[i] || !high[i] {
                let h = p.y - atoll_height(p.x, p.z);
                grounded[i] |= h < 0.;
                high[i] |= h > 4.;
            }
        }
        assert!(grounded.into_iter().all(|v| v) && high.into_iter().all(|v| v));
    }
}

fn smashed(m: &mut Mb, d: V, light: impl Fn(f32, f32) -> V) {
    let mut rng = Rng::new(7453);
    let q = light(0.419, 0.461);
    let contour = |i: usize| {
        let u = (i % 6) as f32 / 6.;
        match (i / 6) % 4 {
            0 => light(u, 0.),
            1 => light(1., u),
            2 => light(1. - u, 1.),
            _ => light(0., 1. - u),
        }
    };
    let mut edge = vec![];
    for j in 0..24 {
        let t = if j % 5 == 0 {
            0.64
        } else {
            rng.range(0.074, 0.44)
        };
        edge.push(contour(j).lerp(q, t) - d * rng.range(0., 0.04));
    }
    loft(m, 6, 5, d, BLACK, |u, t| light(u, t) - d * 0.29);
    for j in 0..24 {
        let a = contour(j);
        let b = contour(j + 1);
        let e = edge[j];
        let f = edge[(j + 1) % 24];
        face(m, [a, b, b - d * 0.31, a - d * 0.31], IRON, 0.516);
        panel(m, [a, b, f, e], d * 0.011, GLASS, 0.73);
        wire(m, &[e, f], 0.007, RIM);
        if j % 3 == 0 {
            wire(m, &[e, a + d * 0.003], 0.005, ALLOY);
        }
    }
    let p = light(0.41, 0.55) - d * 0.155;
    beam(m, p - Y * 0.47, p, 0.31, 0.103, IRON);
    drum(m, p - X * 0.168, p + X * 0.168, 0.072, AGED);
}

// Sponges spring from wet rivet lines, and mats of calcareous algae fan
// out on the upper surfaces. Their hollow centres catch the water's shadow.
fn sponges(m: &mut Mb, rng: &mut Rng, p: V, n: V, r: f32, count: usize) {
    let x = n.any_orthonormal_vector();
    let y = n.cross(x);
    for _ in 0..count {
        let lean = x * rng.sym() + y * rng.sym();
        let d = (n * 0.78 + lean * 0.608 + Y * 0.423).normalize();
        let q = p + lean * r;
        let h = r * rng.range(0.83, 2.68);
        let w = r * rng.range(0.31, 0.59);
        let c = if rng.chance(0.46) { 0xad5139 } else { 0x90613d };
        turn(
            m,
            q,
            d,
            &[
                (-w * 1.27, w, c),
                (0.113 * h, 1.19 * w, c),
                (0.63 * h, 0.90 * w, c),
                (0.89 * h, 1.155 * w, 0xcc8551),
                (h, w, LIME),
                (h * 0.97, w * 0.771, AGED),
                (h * 0.682, w * 0.631, BLACK),
                (h * 0.52, 0.002, BLACK),
            ],
            9,
        );
    }
}

fn colonise(m: &mut Mb, rng: &mut Rng) {
    for s in [-1., 1.] {
        for &(x, t) in &[
            (5.871, 0.70),
            (4.391, 0.408),
            (3.91, 0.316),
            (2.109, 0.531),
            (-2.76, 0.46),
            (-5.19, 0.73),
            (-6.196, 0.891),
        ] {
            let n = skin_normal(x, t, s);
            let p = skin(x, t, s);
            colonies(m, rng, p, n, 15);
            sponges(m, rng, p, n, 0.078, 5);
        }
        for j in 0..19 {
            let x = rng.range(0.422, 5.951);
            let h = rng.range(0.46, 0.812);
            let w = rng.range(0.009, 0.046);
            let len = rng.range(0.06, 0.27);
            let q = |u: f32, t: f32| skin(x + w * u * (1.12 - t), h - len * t, s) + Z * s * 0.008;
            for i in 0..6 {
                let a = i as f32 / 6.;
                let b = a + 1. / 6.;
                face(
                    m,
                    [q(-1., a), q(1., a), q(1., b), q(-1., b)],
                    if j % 3 == 0 { OXIDE } else { AGED },
                    0.76 + 0.28 * a,
                );
            }
        }
        let o = v(2.918, 3.104, s * 2.484);
        for j in 0..10 {
            let n = Y * (j as f32 * 0.497).cos() + Z * (j as f32 * 0.497).sin();
            let p = o + n * 0.646 - X * 0.532;
            colonies(m, rng, p, n, 9);
            if j % 4 == 0 {
                sponges(m, rng, p, n, 0.076, 5);
            }
        }
        for j in 0..14 {
            let d = rng.range(0.741, if s > 0. { 4.12 } else { 8.197 });
            let t = if j % 3 == 0 {
                0.785
            } else {
                rng.range(0.061, 0.73)
            };
            if s > 0. && d > 2.88 && t > 0.21 && t < 0.74 {
                continue;
            }
            let p = airfoil(t, s * d, 1., false);
            colonies(m, rng, p, Y, 12);
            if j % 2 == 0 {
                sponges(m, rng, p, Y, 0.085, 6);
            }
        }
    }
    for (q, h) in [
        (v(2.28, 2.968, 0.405), 0.091),
        (v(3.63, 2.949, 0.463), 0.056),
        (v(2.791, 1.998, 1.036), 0.071),
        (v(5.939, 2.061, 0.), 0.055),
        (v(6.47, 1.784, 0.021), 0.047),
    ] {
        colonies(m, rng, q, Y, 12);
        sponges(m, rng, q, Y, h, 4);
    }
}

fn washed_ashore(m: &mut Mb, rng: &mut Rng, center: V, heading: Quat, rot: Quat) {
    let ground = |x: f32, z: f32| center + heading * v(x, 0.123, z);
    // The chines and fallen wing trap fine sediment. The irregular skirts
    // taper below the real bed and take the same sand shader as the shelf.
    for (x, z, rx, rz, h) in [
        (-1.68, 0.027, 2.28, 1.416, 0.371),
        (1.331, 0.71, 2.41, 0.958, 0.318),
        (3.396, 0.519, 1.835, 0.789, 0.301),
        (0.264, -0.66, 2.447, 0.829, 0.233),
        (-1.821, 7.082, 0.731, 1.464, 0.126),
        (-0.18, 5.69, 0.711, 0.81, 0.132),
    ] {
        let p = ground(x, z);
        let start = m.verts.len();
        loft(m, 47, 13, Y, MILK, |u, t| {
            let a = u * TAU;
            let r = (t + 0.001) * (1. + 0.127 * (a * 5. + x).sin() + 0.064 * (a * 11. + z).cos());
            p + heading
                * v(
                    a.cos() * r * rx,
                    h * (1. - smoothstep(0.07, 1., t)) - 0.031,
                    a.sin() * r * rz,
                )
        });
        for w in &mut m.verts[start..] {
            let [x, _, z] = w.pos;
            let k = fbm2(x * 2., z * 2., 3, 890) * 0.68;
            w.col[..3].copy_from_slice(&mix3(hex(0xd8c596), hex(0x749a91), k));
            w.col[3] = SAND;
        }
        for _ in 0..17 {
            let a = rng.range(0., TAU);
            let p = p + heading * v(a.sin() * rx, 0.014, a.cos() * rz);
            let size = rng.range(0.028, 0.105);
            let start = m.verts.len();
            geology::rubble(
                m,
                p,
                v(1.29, 0.59, 0.86) * size,
                rng.next_u64() as u32 % 2124,
                1,
            );
            for w in &mut m.verts[start..] {
                w.col[..3].copy_from_slice(&hex(0xc9b993));
                w.col[3] = 17.;
            }
        }
    }
    let a = center + rot * v(6.661, 1.471, 0.);
    let b = ground(6.374, 0.688) + Y * 0.033;
    line(m, a, b, 0.22, 0.033, HEMP);
    curve(m, 53, 0.035, HEMP, |t| {
        b + heading
            * v(
                -2.271 * t,
                0.016 * (t * 23.).sin(),
                1.334 * t + 0.251 * (t * 7.9).sin(),
            )
    });
    // Cowl fragments and a torn frame beneath the missing cylinder cover.
    for j in 0..9 {
        let x = rng.range(0.104, 2.751);
        let z = rng.range(2.2, 4.526);
        let p = ground(x, z);
        let d = bearing(rng.range(0., TAU));
        let a = Y.cross(d);
        let len = rng.range(0.243, 0.762);
        let wid = rng.range(0.105, 0.276);
        let c = if j % 3 == 0 { YELLOW } else { STEEL };
        loft(m, 8, 6, Y, c, |u, t| {
            p + d * u * len
                + a * t * wid
                + Y * (0.112 * (PI * t).sin() + 0.042 * (u * 4.).sin() - 0.013)
        });
        colonies(m, rng, p + Y * 0.033, Y, 7);
    }
}
