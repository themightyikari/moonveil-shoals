//! Low, asymmetric groups on bends. Walkable surfaces are finished first.
//! Take one address on a trail, test both verges and use the better bank.
use super::*;
use crate::island::{karst, upland};
use upland::Biome::*;

pub(super) fn slab(
    m: &mut Mesh,
    p: Vec3,
    d: Vec3,
    width: f32,
    depth: f32,
    height: f32,
    ink: Vec3,
    g: &mut Rng,
) {
    let side = d.cross(Y);
    let first = m.vtx.len() as u32;
    let n = 10;
    let rim: [f32; 10] = std::array::from_fn(|_| g.range(0.83, 1.1));
    for (k, (radius, y, bevel)) in [
        (0.79, 0., -0.58),
        (1., 0.39, 0.02),
        (0.88, 0.81, 0.49),
        (0.58, 1., 1.85),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..n {
            let t = TAU * i as f32 / n as f32;
            let ray = d * t.cos() * width + side * t.sin() * depth;
            let q = p + radius * rim[i as usize] * ray + Y * height * y;
            let nx = d * t.cos() / width + side * t.sin() / depth;
            let normal = (nx.normalize() + Y * bevel).normalize();
            let j = m.v(
                q,
                normal,
                ink * g.range(0.86, 1.08),
                84.,
                0.49 + 0.165 * k as f32,
            );
            if k > 0 {
                let nx = first + k as u32 * n + (i + 1) % n;
                m.quad(j - n, nx - n, nx, j)
            }
        }
    }
    let idx = m.v(p + Y * height, Y, ink * 1.17, 84., 1.);
    for i in 0..n {
        m.tri(idx, idx - n + i, idx - n + (i + 1) % n)
    }
}
fn cairn(m: &mut Mesh, p: Vec3, d: Vec3, is_karst: bool, g: &mut Rng) {
    let scale = g.range(0.76, 1.21);
    let ink = if is_karst {
        rgb(0xb6b09c)
    } else {
        rgb(0x817d73)
    };
    let mut at = p - Y * 0.08;
    let count = 3 + g.below(3);
    for i in 0..count {
        let l = 1. - i as f32 / count as f32;
        let width = (0.07 + 0.32 * l) * scale;
        let axis = (d + d.cross(Y) * g.sym() * 0.63).normalize();
        let h = (0.086 + 0.07 * l) * scale;
        slab(
            m,
            at,
            axis,
            width,
            width * 0.73,
            h,
            ink * g.range(0.72, 1.11),
            g,
        );
        at += Y * h * 0.965 + d * g.sym() * 0.021;
    }
}
fn fungus(m: &mut Mesh, p: Vec3, dir: Vec3, r: f32, tip: Vec3, g: &mut Rng) {
    let side = dir.cross(Y);
    let phase = g.f32() * PI;
    let mut last = [0; 13];
    for j in 0..=7 {
        let t = j as f32 / 7.;
        let mut ring = last;
        for i in 0..=12 {
            let a = (i as f32 / 12. - 0.5) * 2.94;
            let v = dir * a.cos() + side * a.sin();
            let q = p + r
                * ((0.1 + t) * v * (0.93 + 0.081 * (phase + 5. * a).sin())
                    + Y * (0.27 * t + 0.053 * t * (a * 7.).sin() - 0.13 * t * t));
            let paint = match j {
                7 => rgb(0xffdea5),
                6 | 3 => tip,
                5 | 2 => tip * 0.79,
                _ => rgb(0x893817),
            };
            let k = m.v(
                q,
                (Y - v * (0.4 - 0.27 * t)).normalize(),
                paint,
                84.,
                0.68 + 0.3 * t,
            );
            ring[i] = k;
            if j > 0 && i > 0 {
                m.quad(last[i - 1], last[i], k, ring[i - 1])
            }
        }
        last = ring
    }
}
fn nurse_log(m: &mut Mesh, p: Vec3, q: Vec3, dir: Vec3, drift: bool, g: &mut Rng) {
    let h = g.range(0.095, 0.173);
    let side =
        (q - p).with_y(0.).normalize().cross(Y) * dir.dot((q - p).normalize().cross(Y)).signum();
    let axis = |t: f32| {
        p.lerp(q, t) + Y * h * (0.48 + 0.37 * (t * PI).sin()) + side * h * 0.41 * (t * PI).sin()
    };
    let shade = if drift { rgb(0xb2a387) } else { rgb(0x63422e) };
    let first = m.vtx.len();
    pipe(m, 10, BARK, 12, |t| {
        (
            axis(t),
            h * (1.12 - 0.39 * t + 0.057 * (t * 24.).sin()),
            shade * (0.81 + 0.31 * t),
            0.84,
        )
    });
    for v in &mut m.vtx[first..] {
        v.motion[3] = -8.;
        if v.n[1] > 0.36 && !drift {
            let moss = rgb(0x6b8833);
            v.col = Vec3::from(v.col).lerp(moss, g.range(0.31, 0.79)).into()
        }
    }
    let a = axis(0.02);
    let b = (axis(0.) - a).normalize();
    pipe(m, 10, 84., 1, |t| {
        (a + b * (t * 0.07), h * (1. - 0.18 * t), rgb(0xb78d59), 0.8)
    });
    let stub = axis(0.68);
    twig(
        m,
        stub,
        stub + (Y - side * 0.5) * h * 2.5,
        h * 0.43,
        h * 0.25,
        shade,
        shade * 1.32,
        BARK,
    );
    if !drift {
        for i in 0..6 {
            let t = 0.13 + 0.11 * i as f32 + g.sym() * 0.03;
            let a = axis(t) + h * (side * 0.65 + Y * (0.54 + g.sym() * 0.22));
            fungus(m, a, side, h * g.range(0.54, 1.14), rgb(0xe88936), g);
        }
    }
}
pub(super) fn add(m: &mut Mesh, spec: world::Spec) {
    for isle in atoll::islands_for(spec.seed, spec.generator) {
        let mut groups = Vec::new();
        for id in [7, 6, 0, 2, 1, 3, 4, 5, 8] {
            for (leg, pair) in upland::trail(isle, id).windows(2).enumerate() {
                let mut g = Rng::new(world::key(
                    spec.seed,
                    0x42454e44,
                    isle.id as i32,
                    id as i32,
                    leg as u64,
                ));
                if pair[0].distance(pair[1]) < 3. || !g.chance(0.66) {
                    continue;
                }
                let loc = pair[0].lerp(pair[1], g.range(0.29, 0.79));
                let delta = pair[1] - pair[0];
                let axis = (isle.a * delta.x + isle.b * delta.z).normalize_or_zero();
                let offset = axis.cross(Y) * if g.chance(0.5) { 1. } else { -1. };
                for f in [1., -1.] {
                    let inward = offset * f;
                    let mid = isle.point(loc.x, loc.z, 0.) - inward * g.range(1.68, 2.35);
                    let (p, n) = terrain::bed_contact(mid.x, mid.z);
                    let (u, v) = isle.local(p);
                    if n.y < 0.89
                        || p.y < 0.61
                        || spec.generator >= 12 && crate::island::garrison::sites::street(p)
                        || (p.y - terrain::floor(p.x, p.z)).abs() > 0.12
                        || karst::reserved(isle, u, v)
                        || upland::sample(isle, u, v).trail > 0.71
                        || groups.iter().any(|a: &Vec3| a.distance(p) < 8.)
                    {
                        continue;
                    }
                    let kind = upland::zone(isle, u, v).biome;
                    if matches!(kind, Mountain | Karst) {
                        if groups.len() > 3 && g.chance(0.49) {
                            continue;
                        }
                        cairn(m, p, axis, kind == Karst, &mut g);
                    } else {
                        if kind == Plains && g.chance(0.83) {
                            continue;
                        }
                        let near = p - axis * g.range(0.52, 1.25);
                        let far = p + axis * g.range(0.62, 1.18);
                        let (a, n0) = terrain::bed_contact(near.x, near.z);
                        let (b, n1) = terrain::bed_contact(far.x, far.z);
                        if n0.y.min(n1.y) < 0.83
                            || (a.y - b.y).abs() > 0.39
                            || (a.lerp(b, 0.5).y - p.y).abs() > 0.1
                        {
                            continue;
                        }
                        nurse_log(m, a, b, inward, kind != Forest, &mut g);
                    }
                    for k in 0..4 {
                        let q = p + axis * g.range(0.41, 1.03) + inward * g.sym() * 0.51;
                        let (s, up) = terrain::bed_contact(q.x, q.z);
                        if up.y > 0.89 && (p.y - s.y).abs() < 0.26 {
                            let w = g.range(0.08, 0.18) / (1. + k as f32 * 0.23);
                            slab(
                                m,
                                s - Y * (w * 0.17),
                                axis,
                                w,
                                w * 0.69,
                                w * 0.56,
                                rgb(0x99947a),
                                &mut g,
                            )
                        }
                    }
                    groups.push(p);
                    break;
                }
            }
        }
    }
}
