//! Small woodland colonies give the bare strips between the trail and
//! mature stands an intermediate height and a broken silhouette.
use super::*;
use crate::island::upland::{self, Kind::*};
fn shrub(m: &mut Mesh, p: Vec3, h: f32, ink: Vec3, leeward: Vec3, g: &mut Rng) {
    m.grow_at(p, |m| {
        let form = variety(p, 0x48454154);
        let angle = g.f32() * TAU;
        for stem in 0..6 {
            let a = angle + GOLD * stem as f32;
            let d = ray(a);
            let size = h * g.range(0.44, 1.14);
            let s = d.cross(Y);
            let at = |t: f32| {
                p + size
                    * (d * [0.39, 0.59, 0.79][form] * t
                        + Y * (0.46 * t + 0.5 * t * t)
                        + leeward * [0.16, 0.25, 0.42][form] * t * t)
            };
            pipe(m, 4, 97., 4, |t| {
                (at(t), 0.015 * size * (1.2 - t), rgb(0x644223), 0.77)
            });
            for j in 1..10 {
                let t = j as f32 * 0.092;
                let q = at(t);
                let shift = if j % 2 == 0 { -1. } else { 1. };
                let branch = (s * shift * 0.68 + d * 0.55 + Y * g.range(0.03, 0.48)).normalize();
                let tip = q + branch * size * (0.42 - t * 0.16);
                let color = ink.lerp(rgb(0xcabe47), 0.44 * t * t) * g.range(0.67, 1.2);
                canopy::shoot(
                    m,
                    q,
                    tip,
                    Y * (size * 0.047),
                    branch.cross(Y) * size * [0.128, 0.092, 0.069][form],
                    color,
                    canopy::LAUREL,
                    g,
                );
            }
        }
    });
}
// Alpine rock ribs run in short, broken lines, with grasses taking root
// in the lee. The foot of each slab samples the same ground as walking.
// Keep the centre of a footpath open even on a very narrow summit.
fn heath(m: &mut Mesh, isle: atoll::Island) {
    let mut g = Rng::new(pass_key(isle, 0x54414c5553484541, 0));
    let wind = ray(isle.phase);
    let start = m.vtx.len();
    for turn in 0..252 {
        if m.vtx.len() - start > 142_000 {
            break;
        }
        let site = 2 + turn % 3;
        let loc = upland::anchor(isle, site) + ray(g.f32() * TAU) * g.range(1.72, 15.7);
        let origin = isle.point(loc.x, loc.z, 0.);
        let Some((pivot, n)) = ground(origin, 6.4) else {
            continue;
        };
        let tangent = n.cross(Y).try_normalize().unwrap_or(wind);
        let dir = (tangent + wind * 0.26).normalize();
        let normal = dir.cross(Y);
        let tint = rgb(0x62584a).lerp(rgb(0x97927c), g.f32());
        let scale = g.range(0.23, 0.94);
        let mut reeds = 0;
        for j in 0..8 {
            let x = (j as f32 - 2.5) * scale;
            let q = pivot + dir * x * 0.66 + normal * scale * g.range(-0.44, 0.43);
            let Some((p, n)) = ground(q, 6.0) else {
                continue;
            };
            let (u, v) = isle.local(p);
            if (p.y - pivot.y).abs() > 1.13
                || n.y < 0.52
                || crate::island::karst::reserved(isle, u, v)
            {
                continue;
            }
            let habitat = sample(isle, u, v);
            if habitat.trail > 0.41 || habitat.forest > 0.72 {
                continue;
            }
            let size = scale * g.range(0.32, 1.05) * (1. - 0.07 * j as f32) * (1. - habitat.trail);
            if j < 5 {
                let high = size * g.range(0.41, 0.85);
                let first = m.vtx.len();
                super::super::wayside::slab(
                    m,
                    p - Y * high * 0.57,
                    dir,
                    size,
                    size * g.range(0.37, 0.69),
                    high,
                    tint,
                    &mut g,
                );
                for v in &mut m.vtx[first..] {
                    let rel = Vec3::from(v.p) - p;
                    let gradient = (n.x * rel.x + n.z * rel.z) / n.y;
                    v.p[1] -= gradient;
                    let vn = Vec3::from(v.n);
                    v.n = (vn + n.with_y(0.) * (vn.y / n.y))
                        .normalize_or_zero()
                        .to_array();
                    if vn.y > 0.71 {
                        v.col = Vec3::from(v.col).lerp(rgb(0x8d9141), 0.34).into();
                    }
                    v.mat = 96.;
                }
            }
            let leaf = rgb(0x667328).lerp(rgb(0xe2b355), g.range(0.03, 0.72));
            for _ in 0..3 {
                let pt = p + normal * size * g.range(0.47, 1.34) + dir * g.sym() * 0.23;
                let Some((at, _)) = ground(pt, 6.) else {
                    continue;
                };
                if (at.y - p.y).abs() > 0.48 {
                    continue;
                }
                let h = g.range(0.14, 0.49);
                tussock(m, at - Y * 0.028, h, leaf, &mut g);
                if reeds == 0 && g.chance(0.16) {
                    shrub(m, at - Y * 0.03, h * 1.68, rgb(0x53672c), wind, &mut g);
                    reeds += 1;
                }
            }
        }
    }
}
pub(super) fn plant(m: &mut Mesh, isle: atoll::Island) {
    heath(m, isle);
    // Geometric scree along the edge of the exposed passes. Re-query
    // each stone on the actual slope so scatter does not hover in space.
    let mut gravel = Rng::new(pass_key(isle, 0x4752414445534c50, 0));
    for site in 0..6 {
        let q = upland::anchor(isle, site);
        for _ in 0..28 {
            let along = q + ray(gravel.f32() * TAU) * gravel.range(1.55, 11.3);
            let base = isle.point(along.x, along.z, 0.);
            let radius = gravel.range(0.08, 0.38);
            let dir = ray(isle.phase + gravel.sym() * 0.36);
            for j in 0..6 {
                let at = base + ray(j as f32 * GOLD) * radius * gravel.range(0.12, 2.31);
                let Some((pt, n)) = ground(at, 0.84) else {
                    continue;
                };
                let (u, v) = isle.local(pt);
                let habitat = sample(isle, u, v);
                let size = radius * gravel.range(0.44, 1.05) * (1. - 0.72 * habitat.trail)
                    / (1. + 0.32 * j as f32);
                if size < 0.026 || n.y < 0.58 {
                    continue;
                }
                let rock = rgb(0x787767)
                    .lerp(rgb(0x494131), habitat.forest)
                    .lerp(rgb(0xad9f83), gravel.f32() * 0.53);
                let k = m.vtx.len();
                let h = size * gravel.range(0.22, 0.72);
                super::super::wayside::slab(
                    m,
                    pt - Y * h * 0.55,
                    dir,
                    size,
                    size * 0.52,
                    h,
                    rock,
                    &mut gravel,
                );
                for v in &mut m.vtx[k..] {
                    let delta = Vec3::from(v.p) - pt;
                    v.p[1] -= (n.x * delta.x + n.z * delta.z) / n.y;
                    v.mat = 96.;
                }
            }
        }
    }
    let start = m.vtx.len();
    let mut g = Rng::new(pass_key(isle, 0x42414e4b53494445, 0));
    let wind = ray(isle.phase);
    for i in 0..980 {
        if m.vtx.len() - start > 192_000 {
            break;
        }
        let d = ray(g.f32() * TAU);
        let q = if i % 2 == 0 {
            let line = upland::trail(isle, g.below(3));
            let k = g.below(7);
            let step = line[k + 1] - line[k];
            line[k].lerp(line[k + 1], g.f32())
                + step.cross(Y).normalize_or_zero() * g.range(1.44, 5.16) * g.sym().signum()
        } else {
            upland::anchor(isle, g.below(6)) + d * g.range(2.2, 17.7)
        };
        let (u, v) = (q.x, q.z);
        let Some((base, n)) = ground(isle.point(u, v, 0.), 0.49) else {
            continue;
        };
        let site = sample(isle, u, v);
        if site.trail > 0.35 || n.y < 0.59 || crate::island::karst::reserved(isle, u, v) {
            continue;
        }
        let kind = upland::zone(isle, u, v).kind;
        let shade = match kind {
            CloudForest | OrchidWood | FernGully => 0x256f33,
            PineRidge | Crags | AlpineMeadow => 0x446334,
            PalmBay | SaltScrub | Dunes => 0x77903e,
            Grassland | Wildflowers | Savanna => 0x90993d,
            _ => 0x507839,
        };
        let height = g.range(0.48, 1.51)
            * if matches!(kind, Grassland | AlpineMeadow | Dunes | Crags | Wildflowers) {
                0.41
            } else {
                1.
            };
        let color = rgb(shade) * g.range(0.75, 1.16);
        shrub(m, base - Y * 0.052, height, color, wind, &mut g);
        for _ in 0..g.below(5) + 2 {
            let pt = base + ray(g.f32() * TAU) * g.range(0.22, 1.17);
            let Some((p, n)) = ground(pt, 0.47) else {
                continue;
            };
            if p.y < base.y - 0.67 || p.y > base.y + 0.63 {
                continue;
            }
            let h = g.range(0.14, 0.53);
            if site.moisture > 0.45 && g.chance(0.51) {
                canopy::fringe(m, p - Y * 0.027, n, h, &mut g)
            } else {
                tussock(
                    m,
                    p - Y * 0.027,
                    h,
                    color.lerp(rgb(0xb89e56), g.range(0.11, 0.64)),
                    &mut g,
                )
            }
        }
    }
}
