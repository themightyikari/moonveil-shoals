//! Satellite ruins follow a shared street bearing. A broken colonnade
//! and its lintels are generated together, including their collision space.
use super::*;
use crate::util::Rng;
use std::sync::RwLock;

struct Pier {
    p: Vec3,
    lean: Vec3,
    h: f32,
    r: f32,
    broken: bool,
    beam: Option<Vec3>,
    seed: u64,
}
struct Court {
    axis: Vec3,
    piers: Vec<Pier>,
}
type Plan = Vec<Vec<Court>>;
static PLAN: RwLock<Option<(world::Spec, Arc<Plan>)>> = RwLock::new(None);
fn at(i: i32, j: i32) -> usize {
    ((j + 16) * 32 + i + 16) as usize
}
fn layout() -> Arc<Plan> {
    let s = world::active();
    if let Some((k, v)) = &*PLAN.read().unwrap() {
        if *k == s {
            return v.clone();
        }
    }
    let finds = discoveries::all();
    let chart = habitat::sites();
    let mut paths = Vec::new();
    clearance::routes(|a, b| paths.push((a, b)));
    let mut store = PLAN.write().unwrap();
    if let Some((k, v)) = &*store {
        if *k == s {
            return v.clone();
        }
    }
    let mut plan: Plan = (0..1024).map(|_| Vec::new()).collect();
    let floor = |p: Vec3| p.with_y(terrain::rock_top(p.x, p.z));
    let mut n = 0;
    let bearing = Rng::new(s.seed ^ 0xe94f17).range(0., 3.14159);
    for j in -16..16 {
        for i in -16..16 {
            // Parallels of the same street can survive on opposing ridges.
            // Adjacent columns still have at least one clear crossing between groups.
            for a in 0..9 {
                let mut g = Rng::new(world::key(s.seed, 0x434f555254, i, j, a));
                let x = (64 * i) as f32 + (a % 3) as f32 * (64. / 3.) + g.range(6.75, 14.58);
                let z = (64 * j) as f32 + (a / 3) as f32 * (64. / 3.) + g.range(6.75, 14.58);
                let site = habitat::column(x, z);
                if site.weights[6] < 0.44
                    || site.dominant() != 6
                    || !g.chance(
                        0.28 + 0.54 * site.weights[6] + 0.14 * (x * 0.046 - z * 0.017).sin(),
                    )
                {
                    continue;
                }
                let c = floor(vec3(x, 0., z));
                if c.y > -3.7
                    || ruins::distance(s.seed, c) < 13.
                    || x.abs().max(z.abs()) > 1006.
                    || chart.iter().any(|p| (*p - c).with_y(0.).length() < 19.)
                    || finds.iter().any(|s| {
                        (s.p - c).with_y(0.).length() < s.radius + 11.
                            || (s.eye - c).with_y(0.).length() < 10.
                    })
                {
                    continue;
                }
                if paths.iter().any(|&(a, b)| {
                    let d = (b - a).with_y(0.);
                    let q = (c - a).with_y(0.);
                    (q - d * (q.dot(d) / d.length_squared().max(0.0001)).clamp(0., 1.))
                        .length_squared()
                        < 64.
                }) {
                    continue;
                }
                let angle = bearing
                    + 0.23 * (x * 0.011 + z * 0.007).sin()
                    + if g.chance(0.34) {
                        std::f32::consts::FRAC_PI_2
                    } else {
                        0.
                    };
                let axis = vec3(angle.cos(), 0., angle.sin());
                let side = axis.cross(Vec3::Y);
                let count = 2 + g.below(4);
                let span = g.range(2.42, 3.13);
                let crown = (c.y + g.range(4.2, 7.5)).min(-1.45);
                let r = g.range(0.28, 0.46);
                let shattered = g.f32();
                let mut piers: Vec<Pier> = Vec::new();
                for k in 0..count {
                    let p = floor(c + axis * ((k as f32 - 0.5 * (count - 1) as f32) * span));
                    let variation = [axis, -axis, side, -side]
                        .iter()
                        .map(|u| (floor(p + *u * r * 1.48).y - p.y).abs())
                        .fold(0.0f32, f32::max);
                    if variation > 0.43
                        || (p.y - c.y).abs() > 1.35
                        || crown - p.y < 2.2
                        || g.chance(0.10)
                    {
                        continue;
                    }
                    let broken = g.chance(0.19 + 0.63 * shattered);
                    let h = if broken {
                        g.range(0.92, (crown - p.y) * 0.84)
                    } else {
                        crown - p.y
                    };
                    let lean = if broken {
                        (axis * g.range(-0.27, 0.27) + side * g.range(-0.23, 0.23)) * h
                    } else {
                        side * g.range(-0.065, 0.065)
                    };
                    if !broken {
                        if let Some(prev) = piers.last_mut() {
                            if !prev.broken
                                && (prev.p - p).dot(axis).abs() < span + 0.1
                                && g.chance(0.83)
                            {
                                prev.beam = Some(p + lean + Vec3::Y * h);
                            }
                        }
                    }
                    piers.push(Pier {
                        p,
                        lean,
                        h,
                        r,
                        broken,
                        beam: None,
                        seed: g.next_u64(),
                    });
                }
                if !piers.is_empty() {
                    n += 1;
                    plan[at(i, j)].push(Court { axis, piers });
                }
            }
        }
    }
    eprintln!("Regional ruins: {n} surviving groups");
    let plan = Arc::new(plan);
    *store = Some((s, plan.clone()));
    plan
}
pub(super) fn reserved(p: Vec3, r: f32) -> bool {
    if world::active().generator < 5 {
        return false;
    }
    let plan = layout();
    let x = (p.x / 64.).floor() as i32;
    let z = (p.z / 64.).floor() as i32;
    let range = if r > 0.18 { 1 } else { 0 };
    for j in (z - range).max(-16)..=(z + range).min(15) {
        for i in (x - range).max(-16)..=(x + range).min(15) {
            for group in &plan[at(i, j)] {
                for b in &group.piers {
                    let delta = p - b.p;
                    if delta.y < -r - 1. || delta.y > r + b.h + 0.7 {
                        continue;
                    }
                    let f = (delta.y / b.h).clamp(0., 1.);
                    if (delta - b.lean * f).with_y(0.).length_squared() < (r + b.r * 1.72).powi(2) {
                        return true;
                    }
                    if let Some(end) = b.beam {
                        if delta.y + r > b.h - 0.25
                            && p.distance_squared(end.lerp(b.p + b.lean + Vec3::Y * b.h, 0.5))
                                < (r + 1.95).powi(2)
                        {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

fn ashlar(m: &mut Mesh, p: Vec3, u: Vec3, a: f32, b: f32, h: f32, tone: f32) {
    let v = u.cross(Vec3::Y);
    let bevel = b.min(h) * 0.19;
    let start = m.vtx.len() as u32;
    for (j, (y, shrink, vertical)) in [
        (-h, bevel, -1.),
        (-h + bevel, 0., -0.26),
        (h - bevel, 0., 0.27),
        (h, bevel, 1.),
    ]
    .into_iter()
    .enumerate()
    {
        let w = a - shrink;
        let l = b - shrink;
        let d = b * 0.23;
        for (k, (x, z)) in [
            (w, l - d),
            (w - d, l),
            (-w + d, l),
            (-w, l - d),
            (-w, -l + d),
            (-w + d, -l),
            (w - d, -l),
            (w, -l + d),
        ]
        .into_iter()
        .enumerate()
        {
            let q = p + u * x + v * z + Vec3::Y * y;
            let n = (Vec3::Y * vertical
                + u * x.signum() * if x.abs() == w { 0.87 } else { 0.16 }
                + v * z.signum() * if z.abs() == l { 0.87 } else { 0.16 })
            .normalize();
            let wash = (0.4 + 0.26 * (q.x * 1.7 + q.z * 0.6).cos() - 0.18 * vertical).clamp(0., 1.);
            let c = vec3(0.85, 0.74, 0.53).lerp(vec3(0.24, 0.45, 0.35), wash) * tone;
            let k = k as u32;
            // Satellite colonnades use the same worn marble as the central court.
            let i = m.v(q, n, c, 4.25, (0.79 + y * 0.36).clamp(0.57, 1.));
            m.motion([22.,0.,0.,0.]);
            if j > 0 {
                let next = i - k + (k + 1) % 8;
                m.quad(i - 8, next - 8, next, i);
            }
        }
    }
    for k in 1..7 {
        m.tri(start, start + k + 1, start + k);
        m.tri(start + 24, start + 24 + k, start + 25 + k);
    }
}
pub(super) fn populate(m: &mut Mesh, i: i32, j: i32) {
    if world::active().generator < 5 || !(-16..16).contains(&i) || !(-16..16).contains(&j) {
        return;
    }
    for court in &layout()[at(i, j)] {
        for &Pier {
            p,
            lean,
            h,
            r,
            broken,
            beam,
            seed,
        } in &court.piers
        {
            let mut g = Rng::new(seed);
            let u = court.axis;
            let y = Vec3::Y;
            let w = r * 1.67;
            ashlar(m, p - y * 0.22, u, w, w, 0.27, 0.8);
            botany::drum(m, p, h, r, lean, broken, &mut g);
            if let Some(end) = beam {
                let top = p + lean + y * h;
                let center = (top + end) * 0.5;
                let a = (top.distance(end) * 0.5) - 0.008;
                ashlar(m, center + y * 0.163, u, a, r * 1.12, 0.19, 1.);
                ashlar(m, center + y * 0.399, u, a, r * 1.32, 0.049, 1.15);
                for k in -4i32..=4 {
                    ashlar(
                        m,
                        center + y * 0.286 + u * (a * k as f32 / 4.65),
                        u,
                        a * 0.063,
                        r * 1.24,
                        0.059,
                        0.85,
                    );
                }
            }
        }
    }
}
