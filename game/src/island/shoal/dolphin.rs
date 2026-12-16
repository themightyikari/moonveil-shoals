//! Bottlenose dolphins share the existing articulated cetacean jaw and
//! fluke rig. Their body stations, fins, skin and stroke are independent.
use crate::{
    fish::{
        meshgen::{self, FishMesh},
        species::*,
        texgen, SpeciesAssets,
    },
    util::{hash2, smoothstep, Curve},
};
use glam::{vec3, Vec3};

fn profile() -> Species {
    let mut s = species(SpeciesId::Orca);
    // Station, upper contour, lower contour and half breadth. The shell
    // generator adds the neck offset and rounded forehead above the jaw.
    let sections: &[[f32; 4]] = &[
        [0., 0., 0., 0.],
        [0.002, 0.006, 0.005, 0.010],
        [0.009, 0.010, 0.009, 0.014],
        [0.024, 0.008, 0.014, 0.016],
        [0.046, 0.003, 0.022, 0.018],
        [0.067, 0.002, 0.027, 0.022],
        [0.074, 0.009, 0.030, 0.026],
        [0.085, 0.026, 0.034, 0.033],
        [0.107, 0.040, 0.040, 0.042],
        [0.140, 0.050, 0.045, 0.048],
        [0.206, 0.062, 0.056, 0.057],
        [0.292, 0.072, 0.069, 0.068],
        [0.381, 0.076, 0.073, 0.069],
        [0.470, 0.073, 0.068, 0.063],
        [0.578, 0.064, 0.057, 0.047],
        [0.706, 0.048, 0.042, 0.031],
        [0.819, 0.034, 0.030, 0.018],
        [0.924, 0.022, 0.021, 0.012],
        [0.964, 0.015, 0.014, 0.014],
        [1., 0.010, 0.010, 0.019],
    ];
    let curve = |k: usize| Curve::new(&sections.iter().map(|a| (a[0], a[k])).collect::<Vec<_>>());
    s.body.dorsal = curve(1);
    s.body.ventral = curve(2);
    s.body.width = curve(3);
    s.eye = EyeSpec {
        u: 0.151,
        y: -0.004,
        r: 0.0079,
    };
    s.mat.iris = [0.125, 0.096, 0.075];
    s.mat.pupil = 0.72;
    s.mat.rough = 0.32;
    s.swim.stride = 1.20;
    s.swim.tail_amp = 0.151;
    s.swim.wavelength = 1.31;
    s.swim.pect_amp = 0.19;
    s.tex_size = 1024;
    s
}

// Sweep the flippers back, hook the dorsal and taper the twin flukes.
// Keep the buried roots in the new, narrower body sections.
fn foil(part: f32, p: Vec3) -> Vec3 {
    if part == PART_DORSAL {
        let t = (p.y - 0.094) / 0.245;
        vec3(
            p.x * 0.73 - 0.027 - 0.094 * t.powi(2),
            0.053 + 0.117 * t,
            p.z * 0.55,
        )
    } else if part == PART_PECT_WING {
        let t = (p.z.abs() - 0.057) / 0.147;
        vec3(
            0.208 + 0.65 * (p.x - 0.252) - t * (0.074 + 0.019 * t),
            p.y * 0.67,
            p.z * (0.61 + 0.17 * t),
        )
    } else {
        vec3(
            -0.49 + (p.x + 0.49) * 0.87 - 0.39 * p.z * p.z,
            p.y * 0.73,
            p.z * 0.805,
        )
    }
}

pub(super) fn mesh() -> FishMesh {
    let mut mesh = meshgen::generate(&profile());
    mesh.radius = 0.;
    for v in &mut mesh.verts {
        let part = v.part;
        let p = Vec3::from(v.pos);
        if part > PART_MOUTH {
            // Seat the tongue inside the beak. The cetacean feeding rig's
            // default pad is wider than the dolphin's entire lower jaw.
            v.pos[1] = -0.022 + (p.y + 0.026) * 0.45;
            v.pos[2] *= 0.32;
            v.nrm = (Vec3::from(v.nrm) / vec3(1., 0.45, 0.32))
                .normalize_or_zero()
                .to_array();
        }
        if part == PART_PECT_WING || part == PART_DORSAL || part == PART_CAUDAL {
            let n = Vec3::from(v.nrm);
            let tangent = n
                .cross(if n.y.abs() < 0.8 { Vec3::Y } else { Vec3::X })
                .normalize_or_zero();
            let axis = |d: Vec3| foil(part, p + 0.0002 * d) - foil(part, p - 0.0002 * d);
            v.nrm = axis(tangent)
                .cross(axis(n.cross(tangent)))
                .try_normalize()
                .unwrap_or(n)
                .to_array();
            let q = foil(part, p);
            v.pos = q.to_array();
            v.aux = if part == PART_CAUDAL {
                [0.5 - q.x, q.y, q.z]
            } else {
                foil(part, Vec3::from(v.aux)).to_array()
            };
        }
        mesh.radius = mesh.radius.max(Vec3::from(v.pos).length());
    }
    mesh
}

fn pigment(u: f32, v: f32, eye: [f32; 4]) -> Vec3 {
    let [eu, ev, du, dv] = eye;
    let spot = |x: f32, w: f32| (-(x / w).powi(2)).exp();
    // A silver saddle pinches behind the dorsal and then follows the wrist.
    let coast = 0.40 + 0.133 * spot(u - 0.52, 0.13) - 0.124 * spot(u - 0.32, 0.15);
    let mut c = vec3(49., 72., 92.).lerp(
        vec3(151., 177., 189.),
        smoothstep(coast - 0.12, coast + 0.097, v),
    );
    let flash = spot(v - (coast + 0.11), 0.057) * spot(u - 0.39, 0.235);
    c += vec3(18., 15., 9.) * flash;
    let belly = 0.647 + 0.12 * spot(u - 0.8, 0.35) - 0.052 * spot(u - 0.05, 0.152);
    c = c.lerp(
        vec3(223., 219., 201.),
        smoothstep(belly - 0.087, belly + 0.085, v),
    );
    let mask = spot(u - eu, du * 2.28) * spot(v - ev, dv * 1.42);
    let stripe = spot(v - ev - 0.66 * (u - eu), 0.039) * spot(u - 0.16, 0.097);
    let beak = smoothstep(0.11, 0.03, u) * smoothstep(0.65, 0.46, v);
    c = c.lerp(
        vec3(30., 44., 51.),
        (mask + stripe * 0.54 + beak * 0.67).min(1.),
    );
    c.lerp(vec3(26., 39., 49.), spot(u - 0.19, 0.006) * spot(v, 0.059))
}

pub(super) fn assets() -> SpeciesAssets {
    let species = profile();
    let mesh = mesh();
    let tex_size = species.tex_size;
    let mut color = Vec::with_capacity((tex_size * tex_size * 4) as usize);
    let mut detail = Vec::with_capacity(color.capacity());
    // Invert the extra texel density near the muzzle and peduncle once.
    let axes: Vec<_> = (0..tex_size)
        .map(|x| {
            let mut lo = 0.;
            let mut hi = 1.;
            let s = (x as f32 + 0.5) / tex_size as f32;
            for _ in 0..14 {
                let u = (lo + hi) * 0.5;
                if meshgen::body_uv(u, 0.)[0] < s {
                    lo = u;
                } else {
                    hi = u;
                }
            }
            lo
        })
        .collect();
    for y in 0..tex_size {
        let t = (y as f32 + 0.5) / tex_size as f32;
        let v = ((t - meshgen::BODY_V0) / (meshgen::BODY_V1 - meshgen::BODY_V0)).clamp(0., 1.);
        for (x, &u) in axes.iter().enumerate() {
            let s = (x as f32 + 0.5) / tex_size as f32;
            let grain = hash2(x as i32, y as i32, 713) - 0.5;
            let col = if t < 0.5 {
                pigment(u, v, mesh.eye_uv)
            } else if t > 0.75 && s > 0.75 {
                vec3(223., 217., 192.)
            } else {
                let edge = (4. * s).fract();
                let span = (4. * t).fract();
                vec3(99., 125., 141.)
                    - vec3(48., 49., 46.) * (0.65 * span + 0.35 * (2. * edge - 1.).abs())
            } + Vec3::splat(grain * 3.6);
            color.extend_from_slice(&[col.x as u8, col.y as u8, col.z as u8, 255]);
            detail.extend_from_slice(&[128, 128, 35, (86. + 7. * grain) as u8]);
        }
    }
    SpeciesAssets {
        species,
        mesh,
        tex_size,
        albedo_mips: texgen::mip_chain_owned(color, tex_size, true),
        detail_mips: texgen::mip_chain_owned(detail, tex_size, false),
    }
}

#[test]
fn bottlenose_has_a_narrow_beak_and_attached_foils() {
    let m = mesh();
    assert!(m.radius < 0.67);
    let mut high = -1f32;
    let mut fluke = 0f32;
    let mut beak = 0f32;
    for v in &m.verts {
        assert!(Vec3::from(v.nrm).is_finite());
        if v.part > PART_MOUTH {
            assert!(v.pos[2].abs() < 0.014 && v.pos[1] > -0.030);
        }
        high = high.max(v.pos[1]);
        if v.part == PART_CAUDAL {
            fluke = fluke.max(v.pos[2].abs());
        }
        if v.pos[0] > 0.445 {
            beak = beak.max(v.pos[2].abs());
        }
    }
    assert!((0.15..0.19).contains(&high));
    assert!((0.15..0.18).contains(&fluke));
    assert!((0.014..0.024).contains(&beak));
}
