//! Fittings use the portrait's normalized bind space. They share the same
//! nod, lean, stride and sleep transforms as the underlying head and coat.
use super::*;
use crate::island::campart::Art;
const MAT: f32 = 113.;
const Z: Vec3 = Vec3::Z;
const BRASS: Vec3 = vec3(0.94, 0.58, 0.16);
const LINEN: Vec3 = vec3(0.86, 0.79, 0.59);

// The padded trim is part of the source coats. Fold it into the vest
// before binding the neck, keeping both sides of each UV seam together.
pub(super) fn fit_coat(m: &mut Mesh, layer: usize, detailed: bool) {
    for v in &mut m.vtx {
        let mut p = Vec3::from(v.p);
        let (y, z) = (p.y, p.z);
        match layer {
            4 => {
                let side = p.x - 0.005;
                let x = side.abs();
                let shoulder = smooth((x - 0.114) / 0.034)
                    * smooth((y - 0.607) / 0.093)
                    * smooth((0.844 - y) / 0.034);
                p.x -= side.signum() * (x - 0.124).max(0.) * shoulder * 0.83;
                p.y -= (y - 0.655).max(0.) * shoulder * 0.53;
                p.z -= (z + 0.022) * shoulder * 0.34;
                let lapel = smooth((y - 0.650) / 0.014)
                    * smooth((0.783 - y) / 0.020)
                    * smooth((z - 0.048) / 0.028)
                    * smooth((0.070 - x) / 0.021)
                    * smooth((0.746 - y + 0.72 * x) / 0.014);
                p.z -= lapel * 0.015;
                let pendant = smooth((0.023 - x) / 0.008) * smooth((y - 0.704) / 0.012);
                let trim = shoulder.max(lapel * (1. - pendant * 0.75));
                let dye = Vec3::ONE.lerp(vec3(0.59, 0.30, 0.085), trim);
                let tint = if detailed { dye.powf(2.18) } else { dye };
                v.col = (Vec3::from(v.col) * tint).into();
            }
            0 => {
                let x = (p.x - 0.005).abs();
                let collar = smooth((x.max(-z) - 0.039) / 0.028)
                    * smooth((0.917 - y) / 0.024)
                    * smooth((y - 0.807) / 0.031);
                p.y -= (y - 0.834).max(0.) * 0.78 * collar;
                p.x -= (p.x - 0.005) * collar * 0.22 * smooth((0.111 - x) / 0.023);
            }
            5 => {
                let side = p.x - 0.010;
                let trim = smooth((side.abs() - 0.051) / 0.020)
                    * smooth((0.117 - side.abs()) / 0.022)
                    * smooth((0.895 - y) / 0.024);
                p.y -= (y - 0.788).max(0.) * trim * 0.78;
                p.x -= side * 0.10 * trim * smooth((y - 0.787) / 0.027);
            }
            _ => return,
        }
        v.p = p.into();
    }
}

// Tuck only the crown under the sweatband in the same bind space as the
// cap. The forehead and visible braid below the band stay in place.
pub(super) fn under_cap(mut p: Vec3) -> Vec3 {
    if p.y < 0.928 {
        return p;
    }
    let (x, z) = (p.x - 0.011, p.z + 0.031);
    let r = (x / 0.073).hypot(z / 0.075);
    if r > 1. {
        let t = ((p.y - 0.928) / 0.014).clamp(0., 1.);
        let amount = t * t * (3. - 2. * t) * (1. - 1. / r);
        p.x -= x * amount;
        p.z -= z * amount;
    }
    p
}

#[test]
fn bakers_hair_stays_inside_band() {
    let mut portrait = Mesh::default();
    super::people::portrait(&mut portrait, 3, 1.);
    let mut tucked = 0;
    for v in portrait.vtx {
        let p = Vec3::from(v.p);
        let q = under_cap(p);
        if p.y < 0.928 {
            assert_eq!(q, p);
        }
        if p.y >= 0.944 {
            assert!(((q.x - 0.011) / 0.073).hypot((q.z + 0.031) / 0.075) < 1.0001);
            tucked += usize::from(p != q);
        }
    }
    assert!(tucked > 0);
}

// The baker's hair sweeps to her left. Fit a single gathered linen cap
// to that profile. The band and all the folds use the same indexed rings.
fn baker_cap(m: &mut Mesh, fine: bool) {
    let steps = if fine { 96 } else { 16 };
    let flax = vec3(0.97, 0.865, 0.701);
    let pine = vec3(0.044, 0.255, 0.166);
    // Elevation, half width, half depth, pleat amplitude, fabric colour.
    let rings = [
        (0.944, 0.074, 0.076, 0., LINEN * 0.68),
        (0.945, 0.080, 0.082, 0., LINEN),
        (0.947, 0.081, 0.083, 0., flax),
        (0.952, 0.081, 0.083, 0., flax),
        (0.953, 0.081, 0.083, 0., pine),
        (0.957, 0.081, 0.083, 0., pine),
        (0.958, 0.081, 0.083, 0., flax),
        (0.969, 0.080, 0.082, 0., flax),
        (0.971, 0.079, 0.081, 0., LINEN * 0.76),
        (0.974, 0.081, 0.084, 0.002, LINEN * 0.87),
        (0.982, 0.088, 0.090, 0.005, flax),
        (0.994, 0.093, 0.095, 0.006, flax),
        (1.006, 0.092, 0.095, 0.005, flax),
        (1.017, 0.086, 0.091, 0.004, flax),
        (1.027, 0.073, 0.081, 0.003, flax),
        (1.035, 0.053, 0.063, 0.0017, flax),
        (1.039, 0.028, 0.038, 0.0006, flax),
        (1.040, 0.011, 0.014, 0., flax),
    ];
    let tau = std::f32::consts::TAU;
    let point = |i: usize, t: f32| {
        let (y, rx, rz, amp, _) = rings[i];
        let (s, c) = t.sin_cos();
        let lift = ((y - 0.970_f32) / 0.07).clamp(0., 1.);
        let pleat = (12. * t + 0.42 * (3. * t).sin() + lift * 0.74).cos();
        let fold = amp * (pleat * 0.76 - 0.24 * (2. * pleat * pleat - 1.));
        let side = s * (rx + fold);
        let front = c * (rz + fold);
        vec3(
            0.011 + side - 0.009 * lift,
            y + 0.036 * front - 0.036 * side + amp * 0.44 * (3. * t).sin(),
            -0.031 + front - 0.012 * lift,
        )
    };
    let first = m.vtx.len() as u32;
    let id = |i: usize, j: usize| first + (i * steps + j % steps) as u32;
    for (i, &(_, _, _, amp, color)) in rings.iter().enumerate() {
        for j in 0..steps {
            let t = tau * j as f32 / steps as f32;
            let across = point(i, t + 0.005) - point(i, t - 0.005);
            let up = point((i + 1).min(rings.len() - 1), t) - point(i.saturating_sub(1), t);
            let n = across.cross(up).normalize_or(Y);
            let depth = (12. * t + 0.42 * (3. * t).sin()).cos();
            let light = 1. - amp * 19. * (1. - depth);
            m.v(point(i, t), n, color * light, MAT, 1.);
            if i > 0 {
                m.quad(id(i - 1, j), id(i - 1, j + 1), id(i, j + 1), id(i, j));
            }
        }
    }
    let cap = m.v(vec3(0.002, 1.0403, -0.043), Y, flax, MAT, 1.);
    let low = m.v(vec3(0.011, 0.943, -0.031), -Y, LINEN * 0.7, MAT, 1.);
    let top = rings.len() - 1;
    for j in 0..steps {
        m.tri(id(top, j), id(top, j + 1), cap);
        m.tri(id(0, j + 1), id(0, j), low);
    }
}

#[test]
fn baker_only_wears_a_cap_over_the_portrait() {
    let mut m = Mesh::default();
    dress(&mut m, &Mesh::default(), 6, LINEN, true);
    assert!(!m.vtx.is_empty());
    assert!(m.vtx.iter().all(|v| v.p[1] > 0.93));
}

#[test]
fn cap_is_closed_with_no_detached_puffs() {
    let mut m = Mesh::default();
    baker_cap(&mut m, true);
    let mut seen = std::collections::BTreeMap::new();
    for face in m.idx.chunks_exact(3) {
        let [a, b, c] = [face[0], face[1], face[2]].map(|i| Vec3::from(m.vtx[i as usize].p));
        assert!((b - a).cross(c - a).length_squared() > 1e-16);
        for i in 0..3 {
            let (a, b) = (face[i], face[(i + 1) % 3]);
            let edges = seen.entry((a.min(b), a.max(b))).or_insert([0, 0]);
            edges[usize::from(a > b)] += 1;
        }
    }
    assert!(seen.values().all(|&e| e == [1, 1]));
    assert!(m.vtx.iter().all(|v| Vec3::from(v.n).is_normalized()));
}

// The warden's nose, lips and chin line up 1.0% of his height to the
// right of the boot centre. These sections wrap under his jaw in +Z.
// At the first section the roots sit just inside the cheeks and chin.
fn warden_beard(m: &mut Mesh, role: usize, fine: bool) {
    let (width, length, hair) = match role {
        5 => (1., 0.023, vec3(0.145, 0.203, 0.140)),
        13 => (1., 0.047, vec3(0.101, 0.163, 0.120)),
        _ => (0.61, 0.015, vec3(0.176, 0.235, 0.171)),
    };
    // Height, rise up the cheeks, half width, front and back of the lock.
    let rows = [
        (0.867, 0.042, 0.038, 0.051, 0.002),
        (0.865, 0.037, 0.041, 0.058, 0.001),
        (0.858, 0.031, 0.041, 0.062, 0.002),
        (0.850, 0.023, 0.038, 0.064, 0.007),
        (0.845, 0.015, 0.034, 0.064, 0.013),
        (0.845 - length * 0.36, 0.009, 0.029, 0.063, 0.023),
        (
            0.845 - length * 0.67,
            0.005,
            if role == 13 { 0.013 } else { 0.021 },
            0.061,
            0.033,
        ),
        (
            0.845 - length * 0.90,
            0.002,
            if role == 13 { 0.013 } else { 0.011 },
            0.057,
            0.043,
        ),
        (0.845 - length, 0., 0.004, 0.054, 0.049),
    ];
    let steps = if fine { 80 } else { 16 };
    let point = |i: usize, t: f32| {
        let (y, rise, rx, front, back) = rows[i];
        let (s, c) = t.sin_cos();
        let f = i as f32 / (rows.len() - 1) as f32;
        let lock = (16. * t + f * 1.7 + (t * 5.).sin() * 1.3).cos();
        let ridge = lock * (f * std::f32::consts::PI).sin() * 0.0021;
        let curl = 0.003 * s * (3. * t + f * 1.6).sin() * f * (1. - f);
        let x = s * (rx * width + ridge) + curl;
        vec3(
            0.0104 + x,
            y + rise * width * width * s * s * s.abs() - 0.03 * x + ridge * f,
            (front + back) * 0.5 + c * ((front - back) * 0.5 + ridge) + 0.02 * x,
        )
    };
    let base = m.vtx.len() as u32;
    let id = |i: usize, j: usize| base + (i * steps + j % steps) as u32;
    for i in 0..rows.len() {
        for j in 0..steps {
            let t = std::f32::consts::TAU * j as f32 / steps as f32;
            let p = point(i, t);
            let across = point(i, t + 0.012) - point(i, t - 0.012);
            let down = point((i + 1).min(rows.len() - 1), t) - point(i.saturating_sub(1), t);
            let normal = down.cross(across).normalize_or(Z);
            let f = i as f32 / (rows.len() - 1) as f32;
            let strands =
                0.12 * (16. * t + f * 1.7 + (t * 5.).sin() * 1.3).cos() + 0.07 * (7. * t - f).cos();
            m.v(p, normal, hair * (0.86 + strands + 0.25 * f), MAT, 1.);
            if i > 0 {
                m.quad(id(i - 1, j), id(i, j), id(i, j + 1), id(i - 1, j + 1));
            }
        }
    }
    let root = m.v(vec3(0.0104, 0.866, 0.024), Y, hair, MAT, 1.);
    let tip = m.v(vec3(0.0104, 0.844 - length, 0.0515), -Y, hair, MAT, 1.);
    let last = rows.len() - 1;
    for j in 0..steps {
        m.tri(id(0, j), id(0, j + 1), root);
        m.tri(id(last, j + 1), id(last, j), tip);
    }
    if role == 13 {
        // A narrow clasp around the gathered lock, following its slope.
        let mut a = Art { m, fine };
        let centre = vec3(0.0104, 0.811, 0.0495);
        let axis = vec3(0., 1., -0.25).normalize();
        a.lathe(
            centre,
            axis,
            &[
                (-0.004, 0.0155),
                (-0.003, 0.017),
                (0.002, 0.018),
                (0.004, 0.019),
            ],
            if fine { 24 } else { 8 },
            BRASS * 0.84,
            MAT,
            true,
        );
    }
}

// Cast through the chosen braid, hairline or leather strap in the actual
// mesh. The lower detail surface can sit several millimetres further in.
// The result is cached with the rest of the outfit.
fn clasp(a: &mut Art, body: &Mesh, x: f32, y: f32, radius: f32, dye: Vec3) {
    let mut front = None;
    let mut depth = f32::NEG_INFINITY;
    for tri in body.idx.chunks_exact(3) {
        let [p, q, r] = [tri[0], tri[1], tri[2]].map(|i| Vec3::from(body.vtx[i as usize].p));
        let (u, v) = (q - p, r - p);
        let area = u.cross(v).z;
        if area.abs() < 1e-10 {
            continue;
        }
        let offset = vec3(x, y, 0.) - p;
        let s = offset.cross(v).z / area;
        let t = u.cross(offset).z / area;
        if s < 0. || t < 0. || s + t > 1. {
            continue;
        }
        let z = p.z + s * u.z + t * v.z;
        if z > depth {
            depth = z;
            let [p, q, r] = [tri[0], tri[1], tri[2]].map(|i| Vec3::from(body.vtx[i as usize].n));
            let n = (p * (1. - s - t) + q * s + r * t).normalize_or(Z);
            front = Some((vec3(x, y, z), n));
        }
    }
    let Some((p, normal)) = front else { return };
    let steps = if a.fine { 16 } else { 8 };
    a.lathe(
        p,
        normal,
        &[
            (-0.46 * radius, radius * 0.66),
            (0., radius),
            (0.18 * radius, radius),
            (0.29 * radius, radius * 0.86),
        ],
        steps,
        BRASS,
        MAT,
        true,
    );
    a.lathe(
        p,
        normal,
        &[
            (0.26 * radius, radius * 0.69),
            (0.42 * radius, radius * 0.71),
            (0.70 * radius, radius * 0.35),
        ],
        8,
        dye,
        MAT,
        true,
    );
}

// The farmer and stable master have swept hair of different depths.
fn brimmed_hat(a: &mut Art, farmer: bool, dye: Vec3) {
    let (centre, brim, fabric) = if farmer {
        (vec3(0.005, 0.952, -0.006), 0.113, vec3(0.78, 0.545, 0.263))
    } else {
        (vec3(0.009, 0.951, 0.), 0.092, vec3(0.338, 0.183, 0.107))
    };
    a.lathe(
        centre,
        Y,
        &[
            (-0.003, brim - 0.005),
            (-0.002, brim),
            (0.002, brim),
            (0.008, 0.067),
            (0.012, 0.065),
            (0.041, 0.060),
            (0.053, 0.056),
            (0.057, 0.043),
        ],
        if a.fine { 40 } else { 12 },
        fabric,
        MAT,
        true,
    );
    a.lathe(
        centre,
        Y,
        &[(0.011, 0.066), (0.021, 0.0645)],
        if a.fine { 40 } else { 12 },
        dye * 0.84,
        MAT,
        false,
    );
}

pub(super) fn dress(m: &mut Mesh, body: &Mesh, role: usize, dye: Vec3, fine: bool) {
    let mut a = Art { m, fine };
    // The merchant and smith already have sculpted beards. The innkeeper
    // and farmer wear braids, and the botanist wears her hair loose.
    match role {
        0 => clasp(&mut a, body, 0.042, 0.792, 0.014, dye),
        1 => clasp(&mut a, body, -0.041, 0.948, 0.010, dye),
        2 | 14 => {
            clasp(&mut a, body, 0.076, 0.753, 0.010, dye);
            if role == 14 {
                clasp(&mut a, body, -0.058, 0.753, 0.010, dye);
            }
        }
        3 => clasp(&mut a, body, -0.041, 0.944, 0.011, dye),
        4 | 16 => {
            for x in [-0.071, 0.080] {
                clasp(&mut a, body, x, 0.683, 0.011, dye);
            }
            if role == 16 {
                clasp(&mut a, body, 0.061, 0.958, 0.014, dye);
            }
        }
        5 | 13 | 15 => warden_beard(m, role, fine),
        6 => baker_cap(m, fine),
        7 => clasp(&mut a, body, 0.043, 0.956, 0.013, dye),
        8 => clasp(&mut a, body, -0.062, 0.941, 0.014, dye),
        9 | 10 => brimmed_hat(&mut a, role == 10, dye),
        11 => {
            let centre = vec3(0.011, 0.946, -0.031);
            let steps = if fine { 40 } else { 12 };
            a.lathe(
                centre,
                Y,
                &[
                    (0., 0.080),
                    (0.018, 0.083),
                    (0.025, 0.084),
                    (0.053, 0.074),
                    (0.071, 0.048),
                    (0.078, 0.024),
                ],
                steps,
                LINEN,
                MAT,
                true,
            );
            a.lathe(
                centre,
                Y,
                &[(0.005, 0.082), (0.015, 0.084)],
                steps,
                dye * 0.61,
                MAT,
                false,
            );
        }
        12 => {
            for x in [-0.041, 0.041] {
                clasp(&mut a, body, x, 0.948, 0.010, dye);
            }
        }
        _ => unreachable!(),
    }
}
