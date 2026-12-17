//! Open-water visitors. The school renderer owns these rigs, without adding
//! process IDs or disturbing the classic tank's serialized species table.
use super::*;
use crate::{fish::SpeciesAssets, island::habitat};
mod rig;
use Kind::*;
pub(in crate::island) const VISITORS: [&str; 8] = [
    "Sea otter",
    "Harbor seal",
    "Swordfish",
    "Anglerfish",
    "Sperm whale",
    "Green turtle",
    "Hawksbill turtle",
    "Leatherback turtle",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Kind {
    Otter,
    Seal,
    Sword,
    Angler,
    Sperm,
    Green,
    Hawksbill,
    Leatherback,
}
pub(super) const ALL: [Kind; 8] = [
    Otter,
    Seal,
    Sword,
    Angler,
    Sperm,
    Green,
    Hawksbill,
    Leatherback,
];
impl Kind {
    pub(super) fn radius(self) -> f32 {
        match self {
            Green | Hawksbill | Leatherback => 0.81,
            Angler => 0.77,
            _ => 0.62,
        }
    }
    pub(super) fn id(self) -> SpeciesId {
        match self {
            Sperm => SpeciesId::Whale,
            Sword => SpeciesId::Bonito,
            _ => SpeciesId::Grouper,
        }
    }
    // Formation, depth range and cruise speed are independent of the animation
    // phase. A paddling otter and a drifting angler cannot share a stroke.
    pub(super) fn rhythm(self) -> f32 {
        match self {
            Otter => 4.9,
            Seal => 3.3,
            Sword => 6.3,
            Angler => 3.4,
            Sperm => 1.51,
            Green => 2.46,
            Hawksbill => 2.8,
            Leatherback => 1.96,
        }
    }
    pub(super) fn asset(self) -> SpeciesAssets {
        let mut species = species(self.id());
        // Visitor skins are procedural in rest coordinates. The tiny fallback
        // material keeps these draws compatible with the common bind layout.
        species.tex_size = 4;
        SpeciesAssets {
            species,
            mesh: self.mesh(false),
            tex_size: 4,
            albedo_mips: vec![vec![255; 64], vec![255; 16], vec![255; 4]],
            detail_mips: vec![vec![128; 64], vec![128; 16], vec![128; 4]],
        }
    }
    pub(super) fn mesh(self, coarse: bool) -> meshgen::FishMesh {
        rig::build(self, coarse)
    }
    pub(super) fn silhouette(self) -> meshgen::FishMesh {
        rig::tier(self, true, true)
    }
    pub(super) fn resident(self, i: i32, j: i32) -> Option<Swimmer> {
        let spec = world::active();
        if spec.generator < 5 || !(-16..16).contains(&i) || !(-16..16).contains(&j) {
            return None;
        }
        let seed = world::key(spec.seed, world::WILDLIFE, i, j, 0xc4562ab3 + self as u64);
        let mut g = Rng::new(seed);
        if !g.chance(match self {
            Otter => 0.85,
            Angler => 0.66,
            Sperm => 0.21,
            Seal => 0.49,
            _ => 0.47,
        }) {
            return None;
        }
        for _ in 0..3 {
            let x = i as f32 * 64. + g.range(10., 54.);
            let z = j as f32 * 64. + g.range(10., 54.);
            let depth = -terrain::rock_top(x, z);
            let (size, radius, velocity, y) = match self {
                Otter if depth > 4.8 && depth < 48. => (
                    g.range(1.16, 1.49),
                    4.2,
                    g.range(0.52, 0.83),
                    -g.range(2.1, 3.5),
                ),
                Seal if depth > 8. => (
                    g.range(1.54, 2.1),
                    7.,
                    g.range(1., 1.54),
                    -g.range(3.5, 7.5),
                ),
                Sword if depth > 16. => (
                    g.range(2.63, 3.9),
                    10.,
                    g.range(2.1, 3.35),
                    -g.range(5., 16.),
                ),
                Angler if depth > 25. => (
                    g.range(0.50, 0.88),
                    2.28,
                    g.range(0.22, 0.36),
                    -depth + g.range(4.2, 8.4),
                ),
                Sperm if depth > 36. => (
                    g.range(9.5, 13.2),
                    12.,
                    g.range(1.45, 2.24),
                    -depth * g.range(0.43, 0.65),
                ),
                Green if depth > 5. && depth < 38. => (
                    g.range(1.08, 1.48),
                    4.32,
                    g.range(0.46, 0.88),
                    -g.range(2.5, 5.4),
                ),
                Hawksbill if depth > 6. && depth < 40. => (
                    g.range(0.89, 1.16),
                    3.8,
                    g.range(0.42, 0.78),
                    -depth + g.range(3.2, 5.1),
                ),
                Leatherback if depth > 17. => (
                    g.range(1.72, 2.3),
                    8.,
                    g.range(0.83, 1.33),
                    -g.range(5.1, 13.5),
                ),
                _ => continue,
            };
            let center = vec3(x, y, z);
            let h = habitat::sample(center);
            let weights: [f32; 7] = match self {
                Otter => [0., 0.17, 1., 0., 0.04, 0., 0.04],
                Seal => [0.42, 0.22, 0.91, 0., 0.84, 0., 0.45],
                Sword => [0.32, 0.04, 0.11, 0.09, 1., 0.26, 0.13],
                Angler => [0.52, 0., 0., 0.81, 0.1, 1., 0.06],
                Sperm => [0.08, 0., 0.04, 0.26, 0.81, 1., 0.07],
                Green => [0.16, 1., 0.61, 0., 0.28, 0., 0.23],
                Hawksbill => [0.49, 0.91, 0.12, 0., 0.41, 0., 0.92],
                Leatherback => [0.4, 0., 0.13, 0.1, 0.91, 0.37, 0.07],
            };
            let suitability = h
                .weights
                .iter()
                .zip(weights)
                .map(|(a, b)| a * b)
                .sum::<f32>();
            if !g.chance(suitability) {
                continue;
            }
            let r = size * self.radius() + 0.10;
            if !terrain::sphere_clear(center, r + 0.24) || center.y + r > -0.85 {
                continue;
            }
            return Some(Swimmer {
                id: self.id(),
                visitor: Some(self),
                dolphin: false,
                lagoon_ray: false,
                lantern: false,
                pigment: seed as u32,
                center,
                angle: g.sym() * 3.14,
                radius,
                speed: velocity / radius,
                length: size,
            });
        }
        None
    }
}
pub(super) fn populate(out: &mut Vec<Swimmer>, i: i32, j: i32) {
    for k in ALL {
        if let Some(a) = k.resident(i, j) {
            if std::env::var_os("MOONVEIL_WILD_LOG").is_some() {
                eprintln!(
                    "Resident {} {:?} size {:.3}",
                    VISITORS[k as usize], a.center, a.length
                );
            }
            out.push(a);
        }
    }
}

pub(super) fn shader(base: &str) -> String {
    // Keep these material additions local to the open world. The older
    // wall and guided Cove use the same source vertices and texture atlas.
    let inject = |source: &str, signature: &str, code: &str| {
        assert!(
            source.contains(signature),
            "Missing island fish hook {signature}"
        );
        source.replacen(signature, &format!("{code}\n{signature}"), 1)
    };
    let shader = inject(
        base,
        "    let mode = S.swim.x;",
        "    if part>15.5 {return visitor_pose(p0,n0,part,flex,swim,bite);}",
    );
    let shader = inject(
        &shader,
        "    if (in.part > 7.5) {",
        r#"
    // Evaluate derivatives before any material-specific early exits.
    let animal_pixel=max(length(dpdx(in.aux)),length(dpdy(in.aux)));
    let flank_width=max(length(dpdx(in.aux.xy)),length(dpdy(in.aux.xy)));
    var shell=ShellFinish(vec3<f32>(0.),0.,0.);
    if in.part>20.5 {shell=chelonian(in,animal_pixel);}
    else if in.part>15.5 {shell.height=visitor_relief(in,animal_pixel);}
    let ridge=vec2<f32>(dpdx(shell.height),dpdy(shell.height));
    if in.part>15.5 {
        n=shell_normal(n,dx,dy,ridge,animal_pixel);
        return visitor_skin(in,n,v,l,animal_pixel,shell);
    }"#,
    );
    let shader = inject(
        &shader,
        "    let base_n = n;",
        r#"
    if is_skin || is_fin {
        let pattern=reef_hide(in,albedo,n,v,flank_width,is_fin);
        albedo=pattern.paint;
        slope+=pattern.relief;
    }"#,
    );
    shader + "\n" + include_str!("fauna/material.wgsl") + "\n" + include_str!("fauna/skin.wgsl")
}
