//! Oral pads and respiratory surfaces. Built once in model space, shared
//! between the colour, shadow and previous-pose draws.
use super::*;

pub(super) const PART_TONGUE: f32 = 9.;

/// The basihyal in fish is a short mound in the floor of the mouth. The
/// cetaceans have a broader, fleshy tongue with a slightly raised free tip.
/// Use the chin hinge, with no throat inset, to keep it below the palate.
pub(super) fn tongue(sp: &Species, out: &mut Builder, lip: Vec3, pivot: f32, drop: f32) {
    let (width, height, setback, tip_flex) = match sp.id {
        SpeciesId::Megalodon => (0.31, 0.052, 0.21, 0.96),
        SpeciesId::Shark => (0.23, 0.045, 0.26, 0.96),
        SpeciesId::Manta => (0.27, 0.046, 0.24, 0.72),
        SpeciesId::Orca => (0.26, 0.065, 0.19, 0.93),
        SpeciesId::Whale => (0.25, 0.066, 0.20, 0.85),
        SpeciesId::Grouper => (0.23, 0.080, 0.19, 0.84),
        SpeciesId::YellowTang | SpeciesId::Idol => (0.12, 0.064, 0.31, 0.78),
        _ => (0.16, 0.069, 0.24, 0.82),
    };
    // A longer beak still keeps the feeding pad tucked into the head.
    let length = lip.x.min(0.50) - pivot;
    let hinge_y = -0.23 * (0.5 - pivot);
    // Keep the short basihyal seated behind the lower teeth as the
    // subterminal jaw swings away from the snout.
    let shark = matches!(sp.id, SpeciesId::Shark | SpeciesId::Megalodon);
    let root = if shark { 0.57 } else { 0.66 };
    let seat = if sp.id == SpeciesId::Megalodon { 0.023 * length } else { 0. };
    let base = out.verts.len() as u32;
    let (rows, ring) = if sp.id == SpeciesId::Sardine {
        (6, 8)
    } else {
        (12, 16)
    };
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        let q = lerp(root, setback, t);
        let section = (PI * t).sin().max(0.).sqrt();
        let center = Vec3::new(pivot + length * (1.0 - q), lerp(lip.y, hinge_y, q) - seat, 0.);
        let flex = -drop * lerp(0.76, tip_flex, (PI * t * 0.5).sin());
        for j in 0..=ring {
            let theta = TAU * (j % ring) as f32 / ring as f32;
            let (s, c) = theta.sin_cos();
            let groove = (-32. * s * s).exp() * c.max(0.) * 0.23;
            // The reef shark's lower jaw is very shallow. Flatten the
            // underside of its pad so the chin stays opaque at rest.
            let y = if shark && c < 0. { c * 0.18 } else { c - groove };
            let offset = Vec3::new(0., height * y, width * s);
            let p = center + length * section * offset;
            let n = Vec3::new(
                0.38 * (2. * t - 1.),
                c * section,
                s * section * (height / width),
            )
            .normalize();
            // The tongue has its own tissue material; UVs are local to the pad.
            let uv = [t, 0.5 + 0.5 * s];
            out.push(
                p,
                n,
                uv,
                PART_TONGUE,
                flex,
                [0., 0.75 + 0.25 * c.max(0.), pivot],
            );
        }
    }
    let first = out.idx.len();
    out.grid(base, rows, ring);
    for tri in out.idx[first..].chunks_exact_mut(3) {
        tri.swap(1, 2);
    }
}

/// Cross-section through the rim, from the attached leading edge to the
/// return under the loose lip. The last row tucks into the skin to seal it.
/// Columns: position across the rim, relief and respiratory displacement.
const RIM: [(f32, f32, f32); 6] = [
    (-1., -0.5, 0.),
    (-0.65, 0.13, 0.18),
    (-0.30, 0.73, 0.70),
    (-0.11, 1., 1.),
    (0., 0.39, 0.72),
    (0.04, -0.67, 0.),
];

/// Negative aux.z is a maximum displacement along the normal. The shader
/// applies breathing only to these vertices; the jaw's hinge stays independent.
pub(super) fn flap(
    out: &mut Builder,
    outward: Vec3,
    rows: u32,
    lift: f32,
    sample: impl Fn(f32, f32) -> (Vec3, [f32; 2], [f32; 2]),
) {
    let base = out.verts.len() as u32;
    let cols = RIM.len() as u32 - 1;
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let fade = (PI * t).sin().max(0.);
        for (offset, relief, weight) in RIM {
            let (skin, uv, [u, v]) = sample(t, offset);
            let p = skin + outward * lift * (0.44 * fade * relief - 0.28 * (1. - fade));
            out.push(p, outward, uv, PART_BODY, 0., [u, v, -lift * fade * weight]);
        }
    }
    out.grid_normals(base, rows, cols);
    for v in &mut out.verts[base as usize..] {
        let n = Vec3::from_array(v.nrm);
        if n.dot(outward) < 0. {
            v.nrm = (-n).to_array();
        }
    }
    for i in 0..rows {
        for j in 0..cols {
            let a = base + i * (cols + 1) + j;
            let b = a + cols + 1;
            out.tri_facing(a, b, a + 1, outward);
            out.tri_facing(a + 1, b, b + 1, outward);
        }
    }
}

pub(super) fn opercula(sp: &Species, out: &mut Builder) {
    if sp.gill_u == 0. {
        return;
    }
    let lift = sp.body.width.eval(sp.gill_u) * if sp.id==SpeciesId::Grouper{0.069}else{0.091};
    let rows = if sp.id == SpeciesId::Sardine { 8 } else { 16 };
    for side in [-1., 1.] {
        flap(out, Vec3::Z * side, rows, lift, |t, offset| {
            let y = lerp(-0.79, 0.64, t);
            let angle = y.acos();
            let u = sp.gill_u - 0.055 * (y - 0.05).powi(2) + offset * 0.046;
            let v = angle / PI;
            (contour(sp, u, side * angle), body_uv(u, v), [u, v])
        });
    }
}

pub(super) fn manta_slits(out: &mut Builder) {
    for side in [-1., 1.] {
        for k in 0..5 {
            flap(out, -Vec3::Y, 8, 0.0044, |s, offset| {
                let t = lerp(0.04, 0.24, s);
                let c = 0.24 + k as f32 * 0.045 + 0.25 * (t - 0.13).powi(2) + offset * 0.026;
                let mut p = manta_surface(t, c, false);
                p.z *= side;
                (p, body_uv(0.5 + t * 0.5, c), [t, c])
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanding_gills_keep_their_surface_orientation() {
        for id in ALL_SPECIES {
            let m = generate(&species(id));
            for face in m.idx.chunks_exact(3) {
                let v = [face[0], face[1], face[2]].map(|i| m.verts[i as usize]);
                if !v.iter().any(|v| v.part == PART_BODY && v.aux[2] < 0.) {
                    continue;
                }
                let normal = |breath: f32| {
                    let [a, b, c] =
                        v.map(|v| Vec3::from(v.pos) - Vec3::from(v.nrm) * v.aux[2] * breath);
                    (b - a).cross(c - a)
                };
                assert!(
                    normal(0.).dot(normal(1.24)) > 0.,
                    "{id:?} folded gill at {:?}",
                    v[0].pos
                );
            }
        }
    }

    #[test]
    fn feeding_pads_move_with_the_chin_and_gills_are_independent() {
        for id in ALL_SPECIES {
            let m = generate(&species(id));
            let pads = m.verts.iter().filter(|v| v.part == PART_TONGUE);
            assert!(pads.clone().any(|v| v.uv[0] == 1.), "{id:?} tongue");
            for v in pads {
                assert!(v.flex < 0. && v.aux[2] > 0. && v.aux[0] == 0.);
                assert!(
                    v.pos[0] > v.aux[2] && v.pos[0] < 0.5,
                    "{id:?} tongue setback"
                );
            }
            let gills = m
                .verts
                .iter()
                .filter(|v| v.part == PART_BODY && v.aux[2] < 0.);
            let cetacean = matches!(id, SpeciesId::Whale | SpeciesId::Orca);
            for side in [-1., 1.] {
                assert_eq!(
                    gills.clone().any(|v| v.pos[2] * side > 0.),
                    !cetacean,
                    "{id:?}"
                );
            }
            for v in gills {
                assert!(
                    v.aux[2] >= -0.015 && v.flex == 0.,
                    "{id:?} independent gills"
                );
                assert!(if id == SpeciesId::Manta {
                    v.nrm[1] < 0.
                } else {
                    v.nrm[2] * v.pos[2] > 0.
                });
            }
        }
    }
}
