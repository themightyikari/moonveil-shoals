use super::*;

#[path = "bones.rs"]
mod bones;
#[path = "glass.rs"]
mod glass;
#[path = "pens.rs"]
mod pens;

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
    let v = m.v(p, n, c, 6., 0.84);
    m.motion([flex, 0.14 * p.x + 0.12 * p.z, 0.41, glow]);
    v
}
// Parallel transport a ring along each bone or stalk. Adjacent limbs can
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
            if glow < 0. {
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
        if owned(f.fall, i, j) {
            bones::place(m, &f)
        }
        if owned(f.cave, i, j) {
            glass::place(m, &f)
        }
        pens::place(m, &f, i, j);
    }
}
