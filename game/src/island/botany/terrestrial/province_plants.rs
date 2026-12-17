//! Small stands of characteristic plants in pockets of suitable ground.
//! Preserving the original root coordinates keeps them clearable by the hoe.
use super::*;
use crate::island::{
    garrison, temples,
    upland::{self, Province},
};

fn reed(m: &mut Mesh, p: Vec3, h: f32, d: usize, g: &mut Rng) {
    m.grow_at(p, |m| {
        let a = g.f32() * TAU;
        let leaf = rgb([0x84933d, 0x549577, 0x4a792e][d]);
        let root = p - Y * 0.048;
        let end = p + (Y + ray(a) * 0.105) * h;
        pedicel(m, root, end, 0.014 * h, leaf, 0.046);
        for k in 0..6 {
            let dir = ray(a + 2.4 * k as f32);
            let high = g.range(0.33, 0.92);
            ribbon(
                m,
                root,
                p + (dir * (1. - high) * 0.74 + Y * high) * h,
                dir.cross(Y) * h * 0.021,
                (Y * 0.16 - dir * 0.05) * h,
                leaf * g.range(0.74, 1.23),
                0.076,
            );
        }
        let head = rgb([0x865334, 0x664131, 0xb8733b][d]);
        pedicel(m, p.lerp(end, 0.82), end, 0.031 * h, head, 0.043);
        pedicel(
            m,
            end,
            end + (end - p) * 0.06,
            0.011 * h,
            rgb(0xe4bb79),
            0.043,
        );
    })
}

fn fir(m: &mut Mesh, p: Vec3, h: f32, d: usize, g: &mut Rng) {
    m.grow_at(p, |m| {
        let axis = Y + ray(g.f32() * TAU) * g.range(0.02, 0.16);
        pedicel(
            m,
            p - 0.06 * Y,
            p + h * axis,
            0.031 * h,
            rgb(0x644732),
            0.005,
        );
        let needle = rgb([0x376052, 0x486054, 0x4a6861][d]);
        for k in 0..23 {
            let at = 0.21 + 0.74 * k as f32 / 23.;
            let dir = ray(k as f32 * 2.37 + p.z);
            let start = p + axis * h * at;
            let len = (1. - at * 0.87) * h * g.range(0.32, 0.47);
            let end = start + (dir - Y * 0.41) * len;
            let side = dir.cross(Y);
            let bough = needle * g.range(0.7, 1.22);
            ribbon(
                m,
                start,
                end,
                side * len * 0.39,
                Y * len * 0.1,
                bough,
                0.013,
            );
            if g.chance(0.75) {
                ribbon(
                    m,
                    start + Y * h * 0.015,
                    end + Y * h * 0.021,
                    side * len * 0.31,
                    Y * len * 0.12,
                    bough.lerp(rgb(0xdfeef7), 0.41 + 0.53 * at),
                    0.013,
                );
            }
        }
    })
}

pub(super) fn populate(m: &mut Mesh, isle: atoll::Island) {
    let start = m.vtx.len();
    for province in [
        Province::Swamp,
        Province::Snow,
        Province::DarkForest,
        Province::Meadow,
        Province::Grassland,
        Province::Plains,
        Province::Coast,
    ] {
        let Some(site) = upland::province_anchor(isle, province) else {
            continue;
        };
        let mut g = Rng::new(pass_key(isle, 0x544f524641, province as u64));
        for _ in 0..if province == Province::Swamp { 29 } else { 15 } {
            let patch = site + ray(g.f32() * TAU) * g.range(0.75, 18.);
            let scale = g.range(0.82, 1.3);
            for member in 0..if province == Province::Snow { 3 } else { 7 } {
                if m.vtx.len() - start > 68000 {
                    return;
                }
                let sample =
                    patch + ray(g.f32() * TAU) * (member as f32).sqrt() * g.range(0.19, 0.79);
                let (p, n) = terrain::bed_contact(sample.x, sample.z);
                if n.y < 0.73
                    || p.y
                        < if province == Province::Swamp {
                            -0.17
                        } else {
                            0.39
                        }
                    || p.y > terrain::height(p.x, p.z) + 0.12
                    || temples::reserved(p)
                    || garrison::sites::wild_grass_blocked(p)
                {
                    continue;
                }
                let (u, v) = isle.local(p);
                if isle.margin(u, v) < 6.
                    || upland::reserve(isle, u, v)
                    || upland::province_at(isle, u, v, p.y) != province
                {
                    continue;
                }
                let d = upland::district_idx(isle, u, v);
                let h = scale * g.range(0.54, 1.19);
                match province {
                    Province::Swamp => reed(m, p, h * [1.35, 0.84, 1.1][d], d, &mut g),
                    Province::Snow => fir(m, p, h * [1.9, 1.18, 0.64][d], d, &mut g),
                    Province::Meadow => spike(
                        m,
                        p,
                        h * 0.58,
                        rgb([0xffc73b, 0xf5dee4, 0x9470f0][d]),
                        &mut g,
                    ),
                    Province::DarkForest => herb(
                        m,
                        p,
                        h * 0.47,
                        rgb([0xb87fd4, 0x6aa588, 0xf6af62][d]),
                        &mut g,
                    ),
                    Province::Grassland => understory::rye(
                        m,
                        p,
                        h * 0.84,
                        ray(isle.phase),
                        rgb([0x89af4a, 0xddbd56, 0x79a138][d]),
                        member % 3 == 0,
                        &mut g,
                    ),
                    Province::Plains => tussock(
                        m,
                        p,
                        h * 0.46,
                        rgb([0xb7ae8d, 0xd6a95b, 0xc39085][d]),
                        &mut g,
                    ),
                    Province::Coast => tussock(
                        m,
                        p,
                        h * 0.33,
                        rgb([0x90a488, 0xafb474, 0xd3bb81][d]),
                        &mut g,
                    ),
                }
            }
        }
    }
}
