//! The small rays of the sand banks share the resident ray's wings,
// gills, turning clearance and animation. Give the upper surface its own
//! markings, painted in disk coordinates so spots stay round near the tips.
use crate::{
    fish::{
        meshgen,
        species::{species, SpeciesId},
        texgen, SpeciesAssets,
    },
    util::{hash2, smoothstep as ramp, vnoise2},
};
use glam::{vec3, Vec3};

fn back(span: f32, chord: f32) -> (Vec3, f32) {
    let leading = 0.42 - 0.276 * span - 0.324 * span.powf(1.68);
    let trailing = -0.5 + 0.35 * span.powf(0.675) - 0.03 * span;
    let x = span * meshgen::MANTA_HALF_SPAN;
    let y = leading + chord * (trailing - leading);
    let cloud = vnoise2(x * 8., y * 5., 721);
    let freckles = vnoise2(93. * x, 107. * y, 132);
    let umber = vec3(82., 56., 39.);
    let sand = vec3(194., 148., 86.);
    let mut col = umber.lerp(sand, 0.14 + 0.58 * cloud + 0.25 * freckles);
    let border = chord.min(1. - chord).min(1. - span);
    let band = ramp(0.09, 0.01, border);
    let lip = ramp(0.022, 0., border);
    col = col.lerp(vec3(47., 40., 36.), 0.79 * band);
    col = col.lerp(vec3(211., 180., 133.), 0.80 * lip);

    // Scattered ocelli with a graphite ring around a bright blue centre.
    // Scatter on the disk instead of on the atlas so they thin toward
    // each taper. Mirroring across the spine avoids a seam in the skin.
    let sx = x * 8.9;
    let sy = y * 8.9;
    let mut nearest = 3.0_f32;
    for i in sx.floor() as i32 - 1..=sx.floor() as i32 + 1 {
        for j in sy.floor() as i32 - 1..=sy.floor() as i32 + 1 {
            if i < 0 || hash2(i, j, 186) < 0.22 {
                continue;
            }
            let rx = sx - i as f32 - (0.15 + 0.7 * hash2(i, j, 183));
            let ry = sy - j as f32 - (0.15 + 0.7 * hash2(i, j, 184));
            let r = 0.105 + 0.221 * hash2(i, j, 185);
            nearest = nearest.min((rx * rx + ry * ry).sqrt() / r);
        }
    }
    let d = nearest + 0.12 * (freckles - 0.5);
    let skin = ramp(0.066, 0.12, border);
    let ocellus = skin * ramp(1.3, 1.04, d);
    let blue = skin * ramp(1.03, 0.75, d);
    let aqua = vec3(41., 130., 232.).lerp(vec3(133., 237., 255.), ramp(0.87, 0., d));
    col = col.lerp(vec3(31., 35., 52.), ocellus);
    col = col.lerp(aqua, blue);
    (col, blue)
}

pub(super) fn assets() -> SpeciesAssets {
    let mut species = species(SpeciesId::Manta);
    species.tex_size = 1024;
    species.mat.irid = 0.075;
    species.swim.stride = 1.14;
    let mesh = meshgen::generate(&species);
    let mut tex = texgen::paint(&species, mesh.eye_uv);
    let n = tex.size as usize;
    // The left half of the ray atlas carries the dorsal surface. The
    // pale belly, slit shadows and gill texture stay on the other half.
    for x in 0..n / 2 {
        let s = (x as f32 + 0.5) / n as f32;
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..14 {
            let t = (lo + hi) * 0.5;
            if meshgen::body_uv(t * 0.5, 0.)[0] < s {
                lo = t;
            } else {
                hi = t;
            }
        }
        for y in 0..n / 2 {
            let t = (y as f32 + 0.5) / n as f32;
            let v = ((t - meshgen::BODY_V0) / (meshgen::BODY_V1 - meshgen::BODY_V0)).clamp(0., 1.);
            if lo < 0.09 && v < 0.04 {
                continue;
            }
            let (c, blue) = back(lo, v);
            let frost = 4.2 * (hash2(x as i32, y as i32, 321) - 0.5);
            let i = 4 * (n * y + x);
            for (k, src) in c.to_array().into_iter().enumerate() {
                tex.albedo[i + k] = (src + frost) as u8;
            }
            tex.detail[i + 2] = (9. + 32. * blue) as u8;
            tex.detail[i + 3] = (127. - 40. * blue) as u8;
        }
    }
    SpeciesAssets {
        species,
        mesh,
        tex_size: tex.size,
        albedo_mips: texgen::mip_chain_owned(tex.albedo, tex.size, true),
        detail_mips: texgen::mip_chain_owned(tex.detail, tex.size, false),
    }
}

#[test]
fn spots_follow_the_taper_and_stay_off_the_wing_rim() {
    let mut spots = 0;
    for x in 0..80 {
        let span = x as f32 / 79.;
        for y in 0..80 {
            let c = y as f32 / 79.;
            let (color, blue) = back(span, c);
            assert!(color.is_finite() && (0.0..=1.0).contains(&blue));
            if y == 0 || y == 79 || x == 79 {
                assert_eq!(blue, 0.);
            }
            spots += usize::from(blue > 0.5);
        }
    }
    assert!((80..1350).contains(&spots), "blue centres {spots}");
}
