//! Short-lived geometry uses scene depth. An incoming shot cannot glow
//! through a closed door or give away a guard on the other side.
use super::*;
use glam::Mat3;
use std::f32::consts::PI;
const LIT: f32 = 20.25;
const HOT: f32 = 110.;
pub(in crate::island) fn gem(m: &mut Mesh, p: Vec3, basis: Mat3, scale: Vec3, tint: Vec3, mat: f32) {
    let first = m.vtx.len() as u32;
    for j in 0..=4 {
        let a = PI * j as f32 / 4.;
        for i in 0..7 {
            let u = TAU * i as f32 / 7.;
            let n = heading(u) * a.sin() + Y * a.cos();
            let v = p + basis * (n * scale);
            m.v(v, basis * (n / scale).normalize_or_zero(), tint, mat, 0.96);
        }
    }
    for j in 0..4 {
        for i in 0..7 {
            let a = first + j * 7 + i;
            let b = first + j * 7 + (i + 1) % 7;
            m.quad(a, a + 7, b + 7, b);
        }
    }
}
fn link(m: &mut Mesh, start: Vec3, end: Vec3, w: f32, tint: Vec3, mat: f32) {
    let Some(d) = (end - start).try_normalize() else {
        return;
    };
    let a = d.any_orthonormal_vector();
    let b = d.cross(a);
    let first = m.vtx.len() as u32;
    for i in 0..5 {
        let phi = i as f32 * TAU / 5.;
        let n = a * phi.cos() + b * phi.sin();
        for q in [start, end] {
            m.v(q + n * w, n, tint, mat, 0.98);
        }
    }
    for i in 0..5 {
        let x = first + i * 2;
        let y = first + (i + 1) % 5 * 2;
        m.quad(x, y, y + 1, x + 1);
    }
}
fn tint(k: Kind) -> Vec3 {
    match k {
        Kind::Spit => vec3(0.41, 1.14, 0.04),
        Kind::Curse | Kind::Bolt => vec3(0.35, 0.52, 2.3),
        Kind::Wave | Kind::Flame => vec3(2.3, 0.34, 0.024),
        _ => vec3(1.21, 0.75, 0.22),
    }
}
pub(super) fn projectile(m: &mut Mesh, b: &Shot, time: f32) {
    let ray = b.vel.normalize_or_zero();
    let a = ray.any_orthonormal_vector();
    let side = a.cross(ray);
    let core = tint(b.kind);
    if matches!(b.kind,Kind::Flame|Kind::Bolt) {
        let fire=b.kind==Kind::Flame;
        for i in 0..18 {
            let t=i as f32/18.;
            let w=t*13.4-time*15.;
            let r=(0.11+t*0.07)*(1.-t*0.42);
            let p=b.p-ray*(t*1.75).min(b.p.distance(b.origin))+(a*w.cos()+side*w.sin())*r;
            let tint=if fire {vec3(3.0,0.65+0.86*(1.-t),0.04)} else {vec3(0.68+t,0.86,3.1)};
            gem(m,p,Mat3::from_rotation_y(w),Vec3::splat((1.-t)*if fire {0.112}else{0.065}),tint,HOT);
        }
    }
    let stone = b.kind == Kind::Stone;
    let color = if stone {
        vec3(0.22, 0.17, 0.12)
    } else {
        core * 1.35
    };
    let rot = Mat3::from_rotation_y(5. * time) * Mat3::from_rotation_z(7. * time);
    gem(
        m,
        b.p,
        rot,
        vec3(1., 0.85, 1.1) * b.radius,
        color,
        if stone { LIT } else { HOT },
    );
    let length = b.p.distance(b.origin).min(1.35);
    for j in 0..3 {
        let mut prev = b.p;
        for i in 1..=7 {
            let t = i as f32 / 7.;
            let u = TAU * (0.85 * t + j as f32 / 3.) - time * 8.;
            let q = b.p - ray * t * length + (a * u.sin() + side * u.cos()) * b.radius * (0.3 + t);
            link(
                m,
                prev,
                q,
                b.radius * 0.21 * (1.1 - t),
                core * (1. - 0.91 * t),
                if stone { LIT } else { HOT },
            );
            prev = q;
        }
    }
}
fn rune(m: &mut Mesh, p: Vec3, r: f32, phase: f32, t: f32, ink: Vec3) {
    let root = p + Y * 0.056;
    let mut last = root + heading(phase) * r;
    for i in 1..=48 {
        let d = heading(i as f32 * TAU / 48. + phase);
        let v = root + d * r;
        if i % 6 != 0 {
            link(m, last, v, 0.015 + 0.014 * t, ink, HOT);
        }
        if i % 6 == 2 {
            let axis = Y.cross(d);
            let h = v - d * 0.33;
            link(m, v - axis * 0.14, h, 0.018, ink, HOT);
            link(m, h, v + axis * 0.14, 0.018, ink, HOT);
            let b = root + d * r * (1. - t);
            link(m, b, b + Y * (0.06 + 0.34 * t), 0.015, ink * 0.85, HOT);
        }
        last = v;
    }
}
pub(super) fn tell(m: &mut Mesh, e: &Enemy) {
    let a = e.action();
    let t = e.phase();
    if e.in_attack() {
        let q = if e.state == Wind { t } else { 1. - t };
        let ink = tint(a.kind) * (0.36 + q);
        if matches!(a.kind, Kind::Curse | Kind::Wave) {
            let (at, r) = if a.kind == Kind::Wave {
                (e.p, a.reach)
            } else {
                (e.aim, 1.73)
            };
            rune(m, at, r, e.age * 0.37, q, ink);
        }
        if a.ranged() && a.kind != Kind::Curse && e.state == Wind {
            let at = e.center() + e.forward() * 0.4 + Y * 0.18;
            for i in 0..6 {
                let u = e.age * 4. + TAU * i as f32 / 6.;
                let v = Y.cross(e.forward()) * u.sin() + Y * u.cos();
                let p = at + v * (0.44 - 0.29 * q);
                gem(
                    m,
                    p,
                    Mat3::IDENTITY,
                    Vec3::splat(0.019 + 0.037 * q),
                    ink,
                    HOT,
                );
            }
        }
    }
    if e.hurt > 0.04 {
        let f = (1. - e.hurt / 0.28).clamp(0., 1.);
        for j in 0..9 {
            let d = heading((j as f32 + 0.3) * 2.4) + Y * unit(e.id() ^ j) * 1.74;
            let p = e.center() + e.forward() * 0.41 + d * f * 0.63 - Y * f * f * 0.45;
            link(
                m,
                p,
                p + d * (0.15 - 0.11 * f),
                0.011,
                vec3(1.83, 0.57, 0.094) * (1. - f),
                HOT,
            );
        }
    }
}
pub(super) fn prize(m: &mut Mesh, d: Drop, t: f32) {
    let copper = vec3(0.87, 0.43, 0.11);
    let hide = vec3(0.29, 0.088, 0.029);
    let p = d.p + Y * 0.165;
    let axes = Mat3::from_rotation_y(unit(d.kind as u64) * TAU);
    gem(m, p, axes, vec3(0.201, 0.19, 0.149), hide, LIT);
    gem(
        m,
        p + Y * 0.187,
        axes,
        vec3(0.109, 0.057, 0.074),
        hide * 1.68,
        LIT,
    );
    gem(
        m,
        p + Y * 0.135,
        axes,
        vec3(0.167, 0.039, 0.119),
        copper,
        LIT,
    );
    for i in 0..7 {
        let offset = heading(i as f32 * 2.4) * 0.24;
        gem(
            m,
            d.p + Y * (0.028 + i as f32 * 0.002) + offset,
            Mat3::IDENTITY,
            vec3(0.061, 0.017, 0.062),
            copper,
            LIT,
        );
    }
    let q = p + Y * (0.45 + 0.062 * (t * 2.7).sin());
    let r = heading(t * 1.76);
    let h = 0.9 + 0.3 * (t * 4.7).sin();
    for sign in [-1., 1.] {
        let a = q + Y * (0.115 * sign * h);
        for b in [q + r * 0.067, q - r * 0.067] {
            link(m, a, b, 0.011, vec3(1.72, 1.14, 0.29), HOT);
        }
    }
}
