//! Whale-class process fish. Models use body length from the nose to the caudal stock.
use super::species::*;
use crate::util::Curve;

fn body(sections: &[[f32; 4]]) -> BodySpec {
    let curve = |c: usize| Curve::new(&sections.iter().map(|s| (s[0], s[c])).collect::<Vec<_>>());
    BodySpec {
        dorsal: curve(1),
        ventral: curve(2),
        width: curve(3),
        pinch: 0.,
        stations: 128,
        ring: 48,
    }
}

pub fn species(id: SpeciesId) -> Species {
    // Position, height above and below the axis and half breadth. Keep broad
    // shoulders, a clean peduncle and a separate, fully lofted caudal fin.
    let orca = id == SpeciesId::Orca;
    let body = if orca {
        body(&[
            [0., 0., 0., 0.],
            [0.002, 0.010, 0.011, 0.016],
            [0.009, 0.018, 0.022, 0.030],
            [0.020, 0.026, 0.034, 0.043],
            [0.034, 0.044, 0.046, 0.055],
            [0.066, 0.071, 0.061, 0.069],
            [0.102, 0.085, 0.071, 0.078],
            [0.164, 0.101, 0.085, 0.088],
            [0.25, 0.113, 0.102, 0.099],
            [0.365, 0.119, 0.113, 0.103],
            [0.475, 0.116, 0.109, 0.094],
            [0.585, 0.100, 0.091, 0.075],
            [0.70, 0.074, 0.064, 0.050],
            [0.810, 0.049, 0.043, 0.028],
            [0.91, 0.031, 0.027, 0.017],
            [0.960, 0.024, 0.020, 0.018],
            [1., 0.014, 0.014, 0.025],
        ])
    } else {
        body(&[
            [0., 0., 0., 0.],
            [0.004, 0.005, 0.006, 0.013],
            [0.020, 0.015, 0.021, 0.034],
            [0.046, 0.029, 0.039, 0.054],
            [0.073, 0.043, 0.057, 0.071],
            [0.116, 0.062, 0.083, 0.089],
            [0.174, 0.082, 0.103, 0.104],
            [0.236, 0.101, 0.117, 0.110],
            [0.326, 0.117, 0.123, 0.118],
            [0.405, 0.122, 0.122, 0.120],
            [0.50, 0.115, 0.109, 0.111],
            [0.586, 0.102, 0.091, 0.093],
            [0.69, 0.083, 0.067, 0.066],
            [0.830, 0.047, 0.036, 0.034],
            [0.93, 0.026, 0.021, 0.021],
            [0.972, 0.026, 0.019, 0.020],
            [1., 0.030, 0.020, 0.018],
        ])
    };
    let (eye, swim, mat) = if orca {
        (
            EyeSpec {
                u: 0.134,
                y: 0.001,
                r: 0.0106,
            },
            SwimSpec {
                mode: SwimMode::DorsoVentral,
                wavelength: 1.44,
                tail_amp: 0.115,
                env: [0.04, -0.44, 1.4],
                pivot: 0.46,
                stride: 0.91,
                fin_ripple: 0.,
                caudal_lag: 0.43,
                pect_amp: 0.13,
            },
            MaterialSpec {
                silver: 0.035,
                rough: 0.38,
                irid: 0.,
                scale_bump: 0.20,
                fin_translucency: 0.,
                iris: [0.225, 0.140, 0.064],
                pupil: 0.61,
            },
        )
    } else {
        (
            EyeSpec {
                u: 0.101,
                y: 0.008,
                r: 0.0106,
            },
            SwimSpec {
                mode: SwimMode::Lateral,
                wavelength: 1.29,
                tail_amp: 0.113,
                env: [0.065, -0.36, 1.295],
                pivot: 0.37,
                stride: 0.72,
                fin_ripple: 0.,
                caudal_lag: 0.48,
                pect_amp: 0.057,
            },
            MaterialSpec {
                silver: 0.105,
                rough: 0.50,
                irid: 0.075,
                scale_bump: 0.36,
                fin_translucency: 0.,
                iris: [0.06, 0.086, 0.102],
                pupil: 0.66,
            },
        )
    };
    Species {
        id,
        body,
        eye,
        swim,
        mat,
        median: Vec::new(),
        caudal: None,
        paired: Vec::new(),
        gill_u: 0.,
        beh: BehaviorSpec {
            base_len: if orca { 5.15 } else { 6.5 },
            min_scale: 0.30,
            max_scale: 1.2,
            speed_idle: if orca {0.12} else {0.14},
            speed_max: if orca {0.42} else {0.46},
            turn_rate: 1.05,
            y_range: (0.4, 0.75),
            z_range: (-9.0, -3.5),
            timid: 0.,
            predator: true,
            schooling: 0.,
        },
        scales: ScaleSpec { count: 0., start_u: 0. },
        tex_size: 2048,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whale_class_jaws_and_different_stroke_planes() {
        for id in [SpeciesId::Orca, SpeciesId::Megalodon] {
            let spec = species(id);
            assert_eq!(
                spec.swim.mode,
                if id == SpeciesId::Orca {
                    SwimMode::DorsoVentral
                } else {
                    SwimMode::Lateral
                }
            );
            let mesh = crate::fish::meshgen::generate(&spec);
            assert!(mesh.verts.iter().any(|v| v.part == PART_BODY && v.flex < -0.29));
            assert!(mesh.verts.iter().any(|v| v.part == PART_CAUDAL && v.flex > 0.65));
        }
    }
}
