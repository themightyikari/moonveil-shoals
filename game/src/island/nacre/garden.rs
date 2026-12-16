use super::*;
#[path = "crown.rs"]
mod crown;
#[path = "thickets.rs"]
mod thickets;

#[path = "pearls.rs"]
mod pearls;
#[path = "shelves.rs"]
mod shelves;
#[path = "vault.rs"]
mod vault;

fn anchored(p: Vec3) -> Vec3 {
    p.with_y(terrain::rock_top(p.x, p.z))
}
fn owned(p: Vec3, i: i32, j: i32) -> bool {
    (p.x / 64.).floor() as i32 == i && (p.z / 64.).floor() as i32 == j
}
fn radial(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
fn vertex(m: &mut Mesh, p: Vec3, n: Vec3, c: Vec3, glow: f32, flex: f32) -> u32 {
    if glow < 0. {
        return m.v(p, n, c, 1., 0.91);
    }
    let v = m.v(p, n, c, 6., 0.84);
    m.motion([flex, 0.14 * p.x + 0.12 * p.z, 0.41, glow]);
    v
}
// Parallel transport a ring along each rib or stalk. Adjacent limbs can
// change their curvature without flipping the faces at an inflection.
fn sweep(
    m: &mut Mesh,
    sides: u32,
    steps: u32,
    flex: f32,
    path: impl Fn(f32) -> (Vec3, f32, Vec3, f32),
) {
    let mut left = Vec3::ZERO;
    let mut previous = 0;
    for j in 0..=steps {
        let t = j as f32 / steps as f32;
        let (p, r, color, glow) = path(t);
        let (lo, ra, _, _) = path((t - 0.006).max(0.));
        let (hi, rb, _, _) = path((t + 0.006).min(1.));
        let axis = (hi - lo).normalize_or(UP);
        let bevel = (ra - rb) / (hi - lo).length().max(0.0001);
        left = (left - axis * axis.dot(left)).normalize_or(axis.any_orthonormal_vector());
        let front = axis.cross(left);
        let start = m.vtx.len() as u32;
        for k in 0..sides {
            let a = TAU * k as f32 / sides as f32;
            let edge = left * a.cos() + front * a.sin();
            let n = (edge + axis * bevel).normalize();
            let stain = (p.x * 17. + p.z * 10. + a * 3. + p.y * 6.4).cos();
            let tint = 0.96 + 0.048 * stain + 0.076 * n.y;
            vertex(
                m,
                p + r * edge * (1. + 0.028 * stain),
                n,
                color * tint,
                glow,
                flex * t * t,
            );
            if j > 0 {
                let next = (k + 1) % sides;
                m.quad(previous + k, previous + next, start + next, start + k)
            }
        }
        if j == 0 || j == steps {
            let pole = vertex(
                m,
                p,
                if j == 0 { -axis } else { axis },
                color * 0.87,
                glow,
                flex * t * t,
            );
            for k in 0..sides {
                let a = start + k;
                let b = start + (k + 1) % sides;
                if j == 0 {
                    m.tri(pole, b, a)
                } else {
                    m.tri(pole, a, b)
                }
            }
        }
        previous = start;
    }
}
// Eroded oval limestone plates, sediment nodules and high pressure folds.
fn ellipsoid(
    m: &mut Mesh,
    p: Vec3,
    axis: Vec3,
    half: Vec3,
    col: Vec3,
    wear: f32,
    glow: f32,
    n: u32,
) {
    let x = UP.cross(axis).normalize_or(Vec3::X);
    let y = axis.cross(x);
    let mut last = 0;
    for j in 0..=n / 2 {
        let v = j as f32 / (n / 2) as f32;
        let (e, c) = ((v - 0.5) * PI).sin_cos();
        let start = m.vtx.len() as u32;
        for k in 0..n {
            let a = k as f32 * TAU / n as f32;
            let normal =
                (axis * (a.cos() * c / half.z) + x * (a.sin() * c / half.x) + y * (e / half.y))
                    .normalize();
            let ripple = (a * 3. + v * 7. + p.z).cos() * c * 0.43
                + (a * 5. - v * 11.).sin() * c * 0.33
                + (v * 18. + p.x).sin() * 0.24;
            let shift = 1. + wear * ripple;
            let offset =
                axis * (a.cos() * c * half.z) + x * (a.sin() * c * half.x) + y * (e * half.y);
            let color = col * (0.87 + 0.16 * normal.y + 0.14 * ripple);
            let pos = p + offset * shift;
            if glow == -2. {
                m.v(pos, normal, col, 74., 1.);
            } else if glow < 0. {
                m.v(
                    pos,
                    normal,
                    color,
                    1.,
                    (0.78 + 0.22 * normal.y).clamp(0.42, 1.),
                );
            } else {
                vertex(m, pos, normal, color, glow, 0.);
            }
            if j > 0 {
                let l = (k + 1) % n;
                m.quad(last + k, last + l, start + l, start + k)
            }
        }
        last = start;
    }
}
pub(in crate::island) fn populate(m: &mut Mesh, i: i32, j: i32) {
    let seed = world::active().seed;
    let center = vec3((64 * i + 32) as f32, 0., (64 * j + 32) as f32);
    for f in fields(seed) {
        if (f.cave - center).abs().max_element() > 97. {
            continue;
        }
        if owned(f.garden, i, j) {
            pearls::place(m, &f)
        }
        if owned(f.cave, i, j) {
            vault::place(m, &f)
        }
        if owned(f.shelf, i, j) {
            shelves::place(m, &f)
        }
    }
}

// Fused whorls of a growing mantle. Sample the actual corrugation on both
// axes so the highlights follow the flutes and the curled-over lip.
const PEARL_WHITE: Vec3 = vec3(0.88, 0.96, 1.);
const BLUSH: Vec3 = vec3(0.97, 0.33, 0.72);
const ICE: Vec3 = vec3(0.26, 0.89, 1.);
const ROCK: Vec3 = vec3(0.219, 0.178, 0.342);
const AMETHYST: Vec3 = vec3(0.58, 0.24, 0.85);
fn mantle(
    m: &mut Mesh,
    p: Vec3,
    forward: Vec3,
    normal: Vec3,
    radius: f32,
    tint: Vec3,
    cup: f32,
    phase: f32,
) {
    let side = normal.cross(forward);
    let ribs = if radius > 1.65 { 16. } else { 10. };
    let n = 6 * ribs as u32;
    let profile = |t: f32, a: f32| {
        let r = t.clamp(0., 1.);
        let lobe = (a * 5. + phase + 0.8 * r).sin();
        let rib = (a * ribs + 0.63 * phase + 0.84 * r).cos();
        let skirt = 0.102 * lobe + 0.096 * (3. * a - phase).cos() + 0.022 * rib;
        let arm = side * a.sin() + forward * a.cos() * 0.84;
        let edge = (1. + skirt) * r;
        let v = r * r * cup
            + 0.041 * rib * r
            + 0.095 * lobe * r * r
            + 0.025 * (a * 3. + phase).sin() * r;
        p + radius * (arm * edge + normal * v)
    };
    let mut prev = 0;
    // Lower, darker return face closes each growth ring.
    let rows = [
        (0.01, -0.24),
        (0.5, -0.15),
        (0.79, -0.088),
        (0.97, -0.048),
        (1., -0.022),
        (1., 0.),
        (0.98, 0.017),
        (0.95, 0.009),
        (0.87, 0.),
        (0.77, 0.),
        (0.66, 0.),
        (0.52, 0.),
        (0.39, 0.),
        (0.21, 0.),
        (0.006, 0.),
    ];
    for (j, &(r, h)) in rows.iter().enumerate() {
        let base = m.vtx.len() as u32;
        for k in 0..n {
            let a = TAU * k as f32 / n as f32;
            let eval = |i: usize| profile(rows[i].0, a) + normal * (rows[i].1 * radius);
            let pos = eval(j);
            let tangent = profile(r, a + 0.012) - profile(r, a - 0.012);
            let near = eval(j.saturating_sub(1));
            let far = eval((j + 1).min(rows.len() - 1));
            let norm = tangent.cross(far - near).normalize_or(normal);
            let striae = 0.5 + 0.5 * (a * ribs + 0.63 * phase + 0.84 * r).cos();
            let edge = if j == 5 || j == 6 {
                1.
            } else if j == 4 || j == 7 {
                0.46
            } else {
                0.
            };
            let pigment = ROCK.lerp(
                tint,
                if j < 4 {
                    0.25
                } else {
                    0.32 + 0.49 * r + 0.19 * striae
                },
            );
            let c = pigment.lerp(
                PEARL_WHITE,
                (if j < 4 { 0. } else { 0.45 * cup * (1. - r) }) + 0.49 * edge,
            );
            vertex(
                m,
                pos,
                norm,
                c * (0.86 + 0.14 * striae + 0.055 * (r * 30. + phase).cos()),
                0.025 + 0.84 * edge + 0.073 * striae,
                0.,
            );
            if j > 0 {
                let l = (k + 1) % n;
                m.quad(prev + k, prev + l, base + l, base + k);
            }
        }
        if j == 0 || j + 1 == rows.len() {
            let pole = vertex(
                m,
                p + normal * (h * radius),
                if j == 0 { -normal } else { normal },
                ROCK.lerp(tint, 0.43),
                0.03,
                0.,
            );
            for k in 0..n {
                let a = base + k;
                let b = base + (k + 1) % n;
                if j == 0 {
                    m.tri(pole, b, a)
                } else {
                    m.tri(pole, a, b)
                }
            }
        }
        prev = base;
    }
}
fn lantern(m: &mut Mesh, p: Vec3, dir: Vec3, h: f32, tint: Vec3, phase: f32) {
    let side = UP.cross(dir).normalize_or(Vec3::X);
    let curve = |t: f32| p + h * (dir * t + side * 0.087 * t * (phase + 4.5 * t).sin());
    let flex = h * 0.069;
    sweep(m, 6, 10, flex, |t| {
        (
            curve(t),
            h * (0.018 + 0.014 * (1. - t)),
            ROCK.lerp(tint, t),
            0.06 + 0.43 * t,
        )
    });
    for (t, r) in [(0.66, 0.029), (0.82, 0.038), (1., 0.06)] {
        let base = m.vtx.len();
        ellipsoid(
            m,
            curve(t),
            side,
            h * r * vec3(0.83, 1.41, 0.83),
            tint.lerp(PEARL_WHITE, t * 0.39),
            0.03,
            1.01,
            8,
        );
        // Give each bulb the same displacement as the stem at its root.
        for v in &mut m.vtx[base..] {
            v.motion[0] = flex * t * t;
        }
    }
}
