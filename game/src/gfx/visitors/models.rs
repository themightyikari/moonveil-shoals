//! Parametric visitors in body lengths. X points along travel, Y up.
//! Rings share the same radial normal at the UV seam, including the tips
//! of the fins. Mesh generation happens once, never during a crossing.
use super::Vertex;
use crate::util::{lerp, smoothstep, Curve, PI, TAU};
use glam::{vec3 as v, Vec3};

const SKIN: f32 = 0.;
const BELLY: f32 = 1.;
const SHELL: f32 = 2.;
const IRIS: f32 = 3.;
const PUPIL: f32 = 4.;
const GLINT: f32 = 5.;
const FIN: f32 = 7.;
const CUP: f32 = 8.;
const SEAM: f32 = 9.;
const RIM: f32 = 10.;
const RAKERS: f32 = 11.;
const PALATE: f32 = 12.;
const WEB: f32 = 10.;

// Joint ids match pose() in the shader.
const STILL: f32 = 0.;
const FORE: f32 = 1.;
const HIND: f32 = 2.;
const ARM: f32 = 3.;
const WING: f32 = 4.;
const CHIN: f32 = 5.;
const MANTLE: f32 = 6.;
const HEAD: f32 = 7.;
const TAIL: f32 = 8.;
const STREAMER: f32 = 9.;

#[derive(Default)]
pub(super) struct Mesh {
    pub(super) vertices: Vec<Vertex>,
    pub(super) indices: Vec<u32>,
}

impl Mesh {
    pub(super) fn add(&mut self, kind: usize) {
        match kind {
            0 => self.turtle(),
            1 => self.cephalopod(false),
            2 => self.cephalopod(true),
            3 => self.shark(false),
            4 => self.shark(true),
            5 => self.plesiosaur(),
            _ => unreachable!(),
        }
    }

    // The callback returns position, an outward reference, and joint weight.
    fn patch(
        &mut self,
        n: u32,
        m: u32,
        closed: bool,
        mat: f32,
        joint: f32,
        side: f32,
        eval: impl Fn(f32, f32) -> (Vec3, Vec3, f32),
    ) {
        let start = self.vertices.len() as u32;
        let index = |i: u32, j: u32| start + i * (m + 1) + j;
        for i in 0..=n {
            for j in 0..=m {
                let (u, w) = (i as f32 / n as f32, j as f32 / m as f32);
                let (p, d, t) = eval(u, if closed && j == m { 0. } else { w });
                self.vertices.push(Vertex {
                    species: 0,
                    p: p.to_array(),
                    n: d.to_array(),
                    uv: [u, w],
                    tags: [mat, joint, t, side],
                });
            }
        }
        for i in 0..=n {
            for j in 0..=m {
                let at = |a, b| Vec3::from(self.vertices[index(a, b) as usize].p);
                let du = at((i + 1).min(n), j) - at(i.saturating_sub(1), j);
                let a = if closed && j == 0 {
                    m - 1
                } else {
                    j.saturating_sub(1)
                };
                let b = if closed && j == m { 1 } else { (j + 1).min(m) };
                let dv = at(i, b) - at(i, a);
                let k = index(i, j);
                let vertex = &mut self.vertices[k as usize];
                let radial = Vec3::from(vertex.n);
                let normal = du
                    .cross(dv)
                    .try_normalize()
                    .unwrap_or_else(|| radial.try_normalize().unwrap_or(Vec3::X));
                let flipped = normal.dot(radial) < 0.;
                vertex.n = if flipped { -normal } else { normal }.to_array();
                if i < n && j < m {
                    let d = k + m + 1;
                    if flipped {
                        self.indices.extend([k, k + 1, d, k + 1, d + 1, d]);
                    } else {
                        self.indices.extend([k, d, k + 1, k + 1, d, d + 1]);
                    }
                }
            }
        }
    }

    fn oval(&mut self, c: Vec3, r: Vec3, mat: f32, joint: f32, t: f32, side: f32) {
        let (n, m) = if r.max_element() > 0.05 {
            (24, 32)
        } else if mat == GLINT {
            (5, 8)
        } else {
            (10, 16)
        };
        self.patch(n, m, true, mat, joint, side, |u, w| {
            let (a, b) = (PI * u).sin_cos();
            let (s, d) = (TAU * w).sin_cos();
            let p = v(-b, a * d, a * s);
            (c + p * r, p, t)
        });
    }

    fn eye(&mut self, c: Vec3, r: f32, side: f32, slit: bool, joint: f32) {
        let axis = Vec3::Z * side;
        self.oval(c, v(1., 0.92, 0.52) * r, IRIS, joint, 1., side);
        let pupil = if slit {
            v(0.83, 0.19, 0.24)
        } else {
            v(0.70, 0.71, 0.28)
        };
        self.oval(c + axis * r * 0.38, pupil * r, PUPIL, joint, 1., side);
        self.oval(
            c + (v(0.26, 0.29, 0.) + axis * 0.62) * r,
            Vec3::splat(0.123 * r),
            GLINT,
            joint,
            1.,
            side,
        );
    }

    // x, centre height, vertical radius and width. Cubic sections give
    // a continuous silhouette from the peduncle to the snout.
    fn trunk(&mut self, rows: &[[f32; 4]], mat: f32, joint: f32) {
        let axis = |k: usize| Curve::new(&rows.iter().map(|p| (p[0], p[k])).collect::<Vec<_>>());
        let (h, r, z) = (axis(1), axis(2), axis(3));
        self.patch(134, 64, true, mat, joint, 0., |t, w| {
            let x = lerp(
                rows[0][0],
                rows.last().unwrap()[0],
                0.5 - 0.5 * (PI * t).cos(),
            );
            let (s, c) = (TAU * w).sin_cos();
            let d = v(0., r.eval(x).max(0.0001) * c, z.eval(x).max(0.0001) * s);
            let texture=if joint==MANTLE {
                let amplitude=if rows.last().unwrap()[0]<0.44{0.055}else{0.016};
                let mottles=(x*93.+9.*c).sin()*(s*16.+11.*c-21.*x).cos();
                1.+amplitude*mottles*smoothstep(0.085,0.161,x)
            } else {1.};
            (v(x, h.eval(x), 0.) + texture*d, d, t)
        });
    }

    // Swept, cambered hydrofoil. Leading and trailing edges taper into a
    // thin wrist instead of forming a flat billboard.
    fn foil(&mut self, points: [Vec3; 3], span: f32, thick: f32, mat: f32, joint: f32, side: f32) {
        let [a, b, c] = points;
        let normal = Vec3::X.cross(c - a).normalize();
        self.patch(41, 26, true, mat, joint, side, |u, w| {
            let t = 0.5 - 0.5 * (PI * u).cos();
            let center = a.lerp(b, t).lerp(b.lerp(c, t), t);
            let (s, d) = (TAU * w).sin_cos();
            let width = (0.75 + 0.55 * (PI * t).sin()) * (1. - t).powf(0.53);
            let tip=if joint==TAIL{1.-0.32*t}else{1.};
            let ripple=if joint==WING{0.055*(t*32.).sin()*(-d).max(0.)}else{0.};
            let offset=(Vec3::X*(d+ripple)*span*tip+normal*s*thick*(1.+0.30*d))*width;
            (center + offset, offset, t)
        });
    }

    fn tube(
        &mut self,
        n: u32,
        m: u32,
        mat: f32,
        joint: f32,
        side: f32,
        shape: impl Fn(f32) -> (Vec3, f32),
    ) {
        self.patch(n, m, true, mat, joint, side, |t, w| {
            let (center, r) = shape(t);
            let tangent = (shape((t + 0.001).min(1.)).0 - shape((t - 0.001).max(0.)).0).normalize();
            let reference = if tangent.z.abs() > 0.98 {
                Vec3::Y
            } else {
                Vec3::Z
            };
            let a = tangent.cross(reference).normalize();
            let (s, c) = (TAU * w).sin_cos();
            let radial = a * c + tangent.cross(a) * s;
            (center + radial * r, radial, t)
        });
    }

    // Split each head on a curved lip. The lining shares its outer
    // vertices and angular weights with both the maxilla and mandible.
    fn feeding_trunk(&mut self, rows: &[[f32; 4]], turtle: bool) {
        let axis = |k: usize| Curve::new(&rows.iter().map(|p| (p[0], p[k])).collect::<Vec<_>>());
        let (h,r,z) = (axis(1),axis(2),axis(3));
        let front=rows.last().unwrap()[0];
        let pivot=if turtle {0.436} else {0.409};
        let columns=48;
        let section = |t:f32, w:f32, lower:bool| {
            let x=lerp(rows[0][0],front,0.5-0.5*(PI*t).cos());
            let tip=smoothstep(pivot,front,x);
            let cut=if turtle {-0.425+0.39*tip-0.14*tip*(1.-tip)} else {-0.415+0.24*tip};
            let a=cut.acos();
            let theta=if lower{lerp(a,TAU-a,w)}else{lerp(-a,a,w)};
            let (s,c)=theta.sin_cos();
            let scale=if turtle {
                // Collared folds immediately behind the beak.
                1.+0.033*(324.*x).sin()*smoothstep(0.37,0.315,x)
            } else {
                1.+0.031*(287.*x).sin()*smoothstep(0.09,0.22,x)*smoothstep(0.39,0.31,x)
            };
            let d=v(0.,r.eval(x)*c*scale,z.eval(x)*s*scale);
            let jaw=smoothstep(pivot,pivot+0.035,x);
            (v(x,h.eval(x),0.)+d,d,if lower{jaw}else{0.})
        };
        for lower in [false,true] {
            let count=if lower{24}else{44};
            let rings=if turtle{116}else{204};
            self.patch(rings,count,false,SKIN,HEAD,0.,|t,w|section(t,w,lower));
        }
        // Close the throat with a continuous lining. The inset falls to
        // zero at the rim so the entire pocket can fold flat at rest.
        for side in [-1.,1.] {
            let rings=if turtle{116}else{204};
            self.patch(rings,columns,false,PALATE,HEAD,side,|t,w|{
                let end=if side>0.{1.}else{0.};
                let (mut p,_,_)=section(t,end,false);
                let (_,_,weight)=section(t,1.-end,true);
                let fold=(PI*w).sin().max(0.).powf(0.67)*weight;
                p.z*=1.-fold;
                p.x-=fold*0.013;
                (p,v(0.,2.*w-1.,side),w*weight)
            });
        }
    }

    fn turtle(&mut self) {
        // Low plastron and overhanging carapace with scalloped marginal scutes.
        self.oval(
            v(-0.045, -0.024, 0.),
            v(0.354, 0.089, 0.241),
            BELLY,
            STILL,
            0.,
            0.,
        );
        self.patch(66, 160, true, SHELL, STILL, 0., |t, w| {
            let a = TAU * w;
            let (s, c) = a.sin_cos();
            let r = (1.68 * t).sin();
            let lip =
                1. + smoothstep(0.81, 1., r) * (0.009 * (24. * a).cos() - 0.035 * (-c).max(0.));
            let x = 0.37 * r * c * lip;
            let z = 0.263 * r * s * (1. + 0.13 * c) * lip;
            let y = 0.166 * (1.68 * t).cos() - 0.018
                + 0.02 * c * r
                + 0.016 * (1. - s.abs()).powi(4) * r
                + 0.004 * (a * 12.).cos() * (PI*r).sin().powi(2)
                + 0.0037*(x*44.).cos()*smoothstep(0.16,0.,z.abs())*(PI*r).sin();
            (v(x - 0.054, y, z), v(x, y + 0.06, z), 0.)
        });
        self.patch(13, 160, true, RIM, STILL, 0., |t, w| {
            let a = TAU * w;
            let (s, c) = a.sin_cos();
            let r = 0.994 * (1. + 0.009 * (24. * a).cos() - 0.035 * (-c).max(0.))
                + 0.009 * (PI * t).sin()
                - 0.037 * t;
            let x = 0.37 * r * c;
            let z = 0.263 * r * s * (1. + 0.13 * c);
            let y = -0.035 + 0.02 * c * r + 0.016 * (1. - s.abs()).powi(4) * r - 0.024 * t;
            (v(x - 0.054, y, z), v(x, -t * 0.2, z), 0.)
        });
        self.feeding_trunk(
            &[
                [0.18, -0.012, 0.045, 0.07],
                [0.283, 0.0, 0.060, 0.062],
                [0.342, 0.028, 0.052, 0.049],
                [0.404, 0.046, 0.077, 0.078],
                [0.462, 0.046, 0.066, 0.061],
                [0.493, 0.031, 0.036, 0.038],
                [0.503, 0.015, 0., 0.],
            ],
            true,
        );
        for side in [-1., 1.] {
            self.eye(v(0.449, 0.068, 0.057 * side), 0.017, side, false, HEAD);
            self.oval(
                v(0.485, 0.066, 0.019 * side),
                v(0.004, 0.004, 0.003),
                SEAM,
                HEAD,
                1.,
                side,
            );
            self.foil(
                [
                    v(0.18, -0.033, 0.116 * side),
                    v(0.272, -0.065, 0.347 * side),
                    v(0.041, -0.118, 0.572 * side),
                ],
                0.102,
                0.032,
                FIN,
                FORE,
                side,
            );
            self.foil(
                [
                    v(-0.267, -0.042, 0.113 * side),
                    v(-0.359, -0.075, 0.212 * side),
                    v(-0.453, -0.059, 0.255 * side),
                ],
                0.074,
                0.023,
                FIN,
                HIND,
                side,
            );
        }
        self.trunk(
            &[
                [-0.49, -0.061, 0., 0.],
                [-0.415, -0.046, 0.022, 0.021],
                [-0.325, -0.031, 0.038, 0.032],
            ],
            SKIN,
            STILL,
        );
    }

    fn plesiosaur(&mut self) {
        self.feeding_trunk(
            &[
                [-0.56, 0., 0., 0.],
                [-0.45, -0.004, 0.021, 0.017],
                [-0.32, 0.005, 0.055, 0.05],
                [-0.21, 0.007, 0.097, 0.111],
                [-0.09, 0.008, 0.1, 0.119],
                [0.034, 0.012, 0.07, 0.083],
                [0.096, 0.02, 0.044, 0.043],
                [0.151, 0.041, 0.037, 0.037],
                [0.207, 0.075, 0.031, 0.030],
                [0.303, 0.155, 0.024, 0.025],
                [0.368, 0.181, 0.021, 0.022],
                [0.407, 0.181, 0.039, 0.039],
                [0.446, 0.174, 0.033, 0.037],
                [0.484, 0.163, 0.018, 0.025],
                [0.502, 0.16, 0., 0.],
            ],
            false,
        );
        for s in [-1., 1.] {
            self.eye(v(0.431, 0.184, 0.036 * s), 0.0093, s, false, STILL);
            self.foil(
                [
                    v(0.0, -0.014, 0.06 * s),
                    v(-0.047, -0.067, 0.239 * s),
                    v(-0.187, -0.082, 0.346 * s),
                ],
                0.068,
                0.017,
                FIN,
                FORE,
                s,
            );
            self.foil(
                [
                    v(-0.245, -0.02, 0.062 * s),
                    v(-0.29, -0.05, 0.232 * s),
                    v(-0.421, -0.064, 0.309 * s),
                ],
                0.062,
                0.018,
                FIN,
                HIND,
                s,
            );
        }
    }

    fn cephalopod(&mut self, octo: bool) {
        if octo {
            // Pear-shaped mantle, collared at the neck. A second shallow layer
            // of brow tissue keeps the eye set into the head as it rotates.
            self.trunk(
                &[
                    [-0.115, -0.018, 0., 0.],
                    [-0.078, -0.02, 0.089, 0.132],
                    [0.016, 0.009, 0.125, 0.145],
                    [0.095, 0.068, 0.114, 0.105],
                    [0.165, 0.114, 0.157, 0.152],
                    [0.271, 0.147, 0.166, 0.159],
                    [0.343, 0.155, 0.121, 0.116],
                    [0.396, 0.162, 0.050, 0.052],
                    [0.404, 0.168, 0., 0.],
                ],
                SKIN,
                MANTLE,
            );
            for side in [-1., 1.] {
                self.oval(
                    v(-0.003, 0.078, 0.105 * side),
                    v(0.074, 0.077, 0.063),
                    SKIN,
                    MANTLE,
                    0.,
                    side,
                );
                self.eye(v(-0.008, 0.091, 0.153 * side), 0.039, side, true, MANTLE);
                self.tube(16, 8, SKIN, MANTLE, side, |t| {
                    let a = PI * t;
                    (
                        v(
                            -0.008 + 0.051 * a.cos(),
                            0.087 + 0.043 * a.sin(),
                            0.144 * side,
                        ),
                        0.012,
                    )
                });
                self.oval(
                    v(0.07, -0.031, 0.092 * side),
                    v(0.065, 0.022, 0.024),
                    BELLY,
                    MANTLE,
                    0.,
                    side,
                );
            }
        } else {
            self.trunk(
                &[
                    [-0.056, 0., 0., 0.],
                    [-0.029, 0.0, 0.047, 0.055],
                    [0.016, 0.003, 0.067, 0.071],
                    [0.068, 0.002, 0.049, 0.055],
                    [0.084, 0., 0.072, 0.073],
                    [0.129, 0., 0.078, 0.075],
                    [0.25, 0.004, 0.071, 0.063],
                    [0.385, 0.009, 0.049, 0.043],
                    [0.486, 0.01, 0.014, 0.013],
                    [0.51, 0.01, 0., 0.],
                ],
                SKIN,
                MANTLE,
            );
            for side in [-1., 1.] {
                self.oval(
                    v(0.013, 0.014, 0.054 * side),
                    v(0.049, 0.047, 0.035),
                    SKIN,
                    MANTLE,
                    0.,
                    side,
                );
                self.eye(v(0.008, 0.013, 0.077 * side), 0.036, side, false, MANTLE);
                self.foil(
                    [
                        v(0.324, 0.008, 0.014 * side),
                        v(0.421, 0.023, 0.136 * side),
                        v(0.307, 0.006, 0.178 * side),
                    ],
                    0.158,
                    0.012,
                    FIN,
                    WING,
                    side,
                );
                self.tube(14, 7, BELLY, MANTLE, side, |t| {
                    (
                        v(
                            0.104 - 0.11 * t,
                            -0.047 - 0.014 * (t * PI).sin(),
                            0.021 * side,
                        ),
                        lerp(0.018, 0.009, t),
                    )
                });
            }
        }
        if octo {
            // Each membrane is supported by two neighbouring arms. The
            // shader uses the two exact arm poses, including their lengths.
            for k in 0..8 {
                let azimuth=TAU*(k as f32+0.31)/8.;
                self.patch(18,14,false,SKIN,WEB,azimuth,|t,w|{
                    let a=azimuth+w*TAU/8.;
                    let radius=v(0.,a.cos(),a.sin());
                    let u=t*(0.226-0.084*(PI*w).sin());
                    let p=v(-0.033-0.695*u,-0.031,0.)+radius*0.088;
                    (p,radius,u)
                });
            }
        }
        for k in 0..if octo { 8 } else { 10 } {
            self.arm(k, octo);
        }
    }

    fn arm(&mut self, k: usize, octo: bool) {
        let long = k >= 8;
        let a = if long {
            if k == 8 {
                1.37
            } else {
                4.73
            }
        } else {
            TAU * (k as f32 + 0.31) / 8.
        };
        let (s, c) = a.sin_cos();
        let radial = v(0., c, s);
        let seed = (k as f32 * 2.39).cos();
        let joint = if long { STREAMER } else { ARM };
        let length = if octo {
            0.695 + 0.073 * seed
        } else if long {
            0.829 + 0.046 * seed
        } else {
            0.413 + 0.061 * seed
        };
        let begin = self.vertices.len();
        // Straight rest strands. The skin and both rows of suckers share
        // each arm's socket, span and normalized distance from the head.
        let root = if octo {
            v(-0.033, -0.031, 0.) + radial * 0.088
        } else {
            v(-0.014, 0., 0.) + radial * if long { 0.020 } else { 0.036 }
        };
        let center = |t: f32| root - Vec3::X * (length * t);
        let radius = |t: f32| {
            if long {
                let shaft = 0.0105 * (1. - 0.31 * t);
                let club = 0.0168 * smoothstep(0.755, 0.872, t) * smoothstep(1., 0.918, t);
                (shaft + club) * (1. - 0.94 * smoothstep(0.957, 1., t))
            } else if octo {
                0.055 * (1. - t).powf(0.94) + 0.0031
            } else {
                0.021 * (1. - t).powf(0.85) + 0.0014
            }
        };
        let count = if octo { 68 } else if long { 84 } else { 59 };
        let normals: Vec<_> = (0..=count).map(|i| {
            let t = i as f32 / count as f32;
            let axis = -Vec3::X;
            let n = glam::Quat::from_axis_angle(axis, 1.38 * seed * (PI * t).sin()) * -radial;
            (n, axis.cross(n), axis)
        }).collect();
        self.patch(count, 16, true, SKIN, joint, a, |t, w| {
            let (y, z, _) = normals[(t * count as f32).round() as usize];
            let (s, c) = (w * TAU).sin_cos();
            let d = y * c + z * s;
            (center(t) + d * radius(t), d, t)
        });
        let rows = if octo {
            19
        } else if long {
            8
        } else {
            8
        };
        for j in 0..rows {
            let u = (j as f32 + 0.5) / rows as f32;
            let t = if long {
                lerp(0.796, 0.961, u)
            } else {
                lerp(0.13, 0.86, u)
            };
            let (y, z, axis) = normals[(t * count as f32).round() as usize];
            let r = radius(t);
            for side in [-1., 1.] {
                let d = (y + z * side * 0.45).normalize();
                let b = axis.cross(d);
                let lip = if octo { 0.39 } else { 0.32 };
                self.patch(6, 12, true, CUP, joint, a, |u, w| {
                    let (s, c) = (TAU * w).sin_cos();
                    let spread = 1. - u;
                    let dome=0.976+0.246*(-((u-0.32)/0.213).powi(2)).exp()+0.034*u;
                    (
                        center(t) + r * (d * dome + (axis * s + b * c) * spread * lip),
                        d,
                        t,
                    )
                });
            }
        }
        for v in &mut self.vertices[begin..] {
            v.uv[1] = length;
        }
    }

    fn shark(&mut self, whale: bool) {
        if whale {
            // A full terminal aperture. The cheek and buccal lining share
            // the last ring, including the lower jaw's angular weight.
            let rows = [
                [-0.42, 0.0, 0.013, 0.011],
                [-0.32, 0.0, 0.032, 0.027],
                [-0.22, 0.002, 0.054, 0.043],
                [-0.087, 0.0, 0.083, 0.069],
                [0.04, 0.002, 0.106, 0.091],
                [0.17, 0.0, 0.112, 0.109],
                [0.26, -0.002, 0.098, 0.117],
                [0.338, -0.013, 0.071, 0.113],
                [0.39, -0.022, 0.04, 0.100],
                [0.413, -0.024, 0.023, 0.091],
                [0.419, -0.024, 0.016, 0.085],
            ];
            let axis =
                |k: usize| Curve::new(&rows.iter().map(|p| (p[0], p[k])).collect::<Vec<_>>());
            let (h, r, z) = (axis(1), axis(2), axis(3));
            let profile = |t: f32, w: f32| {
                let x = lerp(-0.42, 0.419, 0.5 - 0.5 * (PI * t).cos());
                let (s, c) = (TAU * w).sin_cos();
                let broad = smoothstep(0.187, 0.41, x);
                let jaw = smoothstep(0.233, 0.416, x) * smoothstep(0.37, -0.65, c);
                let cheek = smoothstep(0.17, 0.215, x) * smoothstep(0.34, 0.30, x);
                let g = (x + 0.017 * c * c - 0.209) / 0.019;
                let grooves = smoothstep(-0.5, 0.1, g)
                    * smoothstep(4.5, 4., g)
                    * smoothstep(0.84, 0.39, c.abs())
                    * (-((g - g.round()) * 7.).powi(2)).exp();
                let keels = smoothstep(-0.4, -0.24, x)
                    * smoothstep(0.23, 0.09, x)
                    * smoothstep(0.0, 0.41, c);
                let ridges = keels * (0.5 + 0.5 * (c * 23.).cos()).powi(4) * 0.0047;
                let d = v(
                    -0.028 * s * s * broad,
                    r.eval(x) * c * (1. + 0.35 * s * s * broad),
                    s * (z.eval(x) + ridges - 0.0048 * cheek * grooves),
                );
                (v(x, h.eval(x), 0.) + d, v(broad * 0.013, d.y, d.z), jaw)
            };
            self.patch(180, 76, true, SKIN, CHIN, 0., profile);
            self.patch(24, 76, true, RAKERS, CHIN, 0., |u, w| {
                let (p, _, weight) = profile(1., w);
                let (s, c) = (TAU * w).sin_cos();
                let center = v(0.295, -0.022, 0.);
                let q = p.lerp(center, u * u) + v(-0.012, 0.008 * c, 0.004 * s) * (PI * u).sin();
                (q, v(1., -c, -s), weight * (1. - u * u))
            });
            for side in [-1., 1.] {
                self.eye(v(0.351, 0.004, 0.102 * side), 0.009, side, false, STILL);
                self.oval(
                    v(0.372, -0.009, 0.093 * side),
                    v(0.005, 0.002, 0.005),
                    SEAM,
                    STILL,
                    0.,
                    side,
                );
            }
        } else {
            self.trunk(
                &[
                    [-0.42, 0.0, 0.012, 0.009],
                    [-0.332, -0.004, 0.022, 0.019],
                    [-0.225, -0.002, 0.039, 0.031],
                    [-0.072, 0.004, 0.062, 0.054],
                    [0.048, 0.002, 0.079, 0.065],
                    [0.162, -0.002, 0.073, 0.068],
                    [0.242, 0.001, 0.057, 0.058],
                    [0.302, 0.007, 0.038, 0.054],
                    [0.362, 0.021, 0.028, 0.041],
                    [0.398, 0.018, 0., 0.],
                ],
                SKIN,
                STILL,
            );
            // Underslung arch. The leading edge of the lower lip and
            // the buccal lining share the same curve and gape weight.
            let rim=|t:f32|{
                let s=2.*t-1.;
                let p=v(0.317-0.057*s*s,-0.028-0.005*s*s,0.045*s);
                (p,1.-s*s)
            };
            self.patch(44,22,false,SKIN,CHIN,0.,|t,w|{
                let (p,weight)=rim(t);
                let h=weight*(PI*w).sin().max(0.);
                let chin=p+v(-0.064*w,-0.014*h.sqrt()-0.014*w,0.);
                (chin,-Vec3::Y,weight*(1.-w))
            });
            self.patch(44,18,false,PALATE,CHIN,0.,|t,w|{
                let (p,weight)=rim(t);
                (p-Vec3::X*(0.007*(PI*w).sin()*weight),Vec3::X,w*weight)
            });
            // Broad scalloped cephalofoil and eyes at its lateral extremities.
            for side in [-1., 1.] {
                self.patch(60, 44, true, SKIN, STILL, side, |t, w| {
                    let (s, c) = (w * TAU).sin_cos();
                    let center = v(
                        0.347 - 0.075 * t * t + 0.006 * (t * PI * 3.).sin(),
                        0.012 + 0.008 * t,
                        0.184 * side * t,
                    );
                    let taper = smoothstep(1., 0.929, t).sqrt();
                    let chord = (0.058 - 0.025 * (PI * t).sin() - 0.023 * t) * taper;
                    let d = v(c * chord, s * (0.032 - 0.012 * t) * taper, 0.);
                    (center + d, d, t)
                });
                self.eye(v(0.285, 0.024, 0.179 * side), 0.0105, side, false, STILL);
                self.oval(
                    v(0.31, 0.008, 0.148 * side),
                    v(0.011, 0.003, 0.006),
                    SEAM,
                    STILL,
                    0.,
                    side,
                );
            }
        }
        // Narrow peduncle, heterocercal caudal lobes, and a swept first dorsal.
        let d = if whale { 1. } else { 0.78 };
        self.foil(
            [v(-0.40, 0., 0.), v(-0.424, 0.075, 0.), v(-0.552, 0.193, 0.)],
            0.051,
            0.013,
            FIN,
            TAIL,
            0.,
        );
        self.foil(
            [
                v(-0.406, 0., 0.),
                v(-0.424, -0.046, 0.),
                v(-0.497, -0.115 * d, 0.),
            ],
            0.047,
            0.011,
            FIN,
            TAIL,
            0.,
        );
        let back = if whale { -0.016 } else { 0.022 };
        self.foil(
            [
                v(back, 0.054 * d, 0.),
                v(back - 0.025, 0.142 * d, 0.),
                v(back - 0.111, 0.211, 0.),
            ],
            0.103,
            0.021,
            FIN,
            STILL,
            0.,
        );
        self.foil(
            [
                v(-0.256, 0.028, 0.),
                v(-0.269, 0.063, 0.),
                v(-0.299, 0.081, 0.),
            ],
            0.041,
            0.010,
            FIN,
            STILL,
            0.,
        );
        self.foil(
            [
                v(-0.274, -0.023, 0.),
                v(-0.278, -0.044, 0.),
                v(-0.306, -0.066, 0.),
            ],
            0.033,
            0.010,
            FIN,
            STILL,
            0.,
        );
        for side in [-1., 1.] {
            self.foil(
                [
                    v(0.134, -0.025, 0.049 * side),
                    v(0.101, -0.091, 0.175 * side * d),
                    v(-0.046, -0.118, 0.259 * side * d),
                ],
                0.092 * d,
                0.019,
                FIN,
                FORE,
                side,
            );
            self.foil(
                [
                    v(-0.118, -0.037, 0.019 * side),
                    v(-0.148, -0.057, 0.046 * side),
                    v(-0.211, -0.078, 0.063 * side),
                ],
                0.054 * d,
                0.009,
                FIN,
                HIND,
                side,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn head_and_palate_follow_the_same_hinge() {
        for id in [0, 5] {
            let mut mesh = Mesh::default();
            mesh.add(id);
            let skin = mesh.vertices.iter().filter(|v| v.tags[0] == SKIN && v.tags[1] == HEAD);
            let palate = mesh.vertices.iter().filter(|v| v.tags[0] == PALATE);
            assert!(palate.clone().any(|v| v.tags[2] == 1.));
            for v in palate.filter(|v| matches!(v.uv[1], 0.0 | 1.0) && v.uv[0] > 0.7) {
                let p = Vec3::from(v.p);
                assert!(skin.clone().any(|s| s.tags[2] == v.tags[2] &&
                    Vec3::from(s.p).distance(p) < 1e-5), "visitor {id} mouth");
            }
        }
    }

    #[test]
    fn webbing_reaches_all_eight_sockets() {
        let mut mesh = Mesh::default();
        mesh.add(2);
        let phases = |joint| mesh.vertices.iter()
            .filter(|v| v.tags[1] == joint && v.tags[2] == 0.)
            .map(|v| v.tags[3].to_bits()).collect::<BTreeSet<_>>();
        assert_eq!(phases(WEB), phases(ARM));
    }

    #[test]
    fn sucker_rows_inherit_each_arm_phase() {
        for (id, count) in [(1, 10), (2, 8)] {
            let mut mesh = Mesh::default();
            mesh.add(id);
            let phases = |mat| {
                mesh.vertices
                    .iter()
                    .filter(|v| v.tags[0] == mat && (v.tags[1] == ARM || v.tags[1] == STREAMER))
                    .map(|v| (v.tags[1].to_bits(), v.tags[3].to_bits()))
                    .collect::<BTreeSet<_>>()
            };
            let arms = phases(SKIN);
            assert_eq!(arms.len(), count);
            assert_eq!(arms, phases(CUP));
        }
    }

    #[test]
    fn filter_basket_and_lips_share_the_hinge_throughout_the_cycle() {
        let mut mesh = Mesh::default();
        mesh.add(4);
        let rim = mesh
            .vertices
            .iter()
            .filter(|v| v.tags[0] == RAKERS && v.uv[0] == 0.);
        assert!(rim.clone().any(|v| v.tags[2] == 1.));
        assert!(rim.clone().any(|v| v.tags[2] == 0.));
        for point in rim {
            assert!(mesh.vertices.iter().any(|v| v.tags[0] == SKIN
                && v.tags[1] == CHIN
                && v.tags[2] == point.tags[2]
                && v.p == point.p));
        }
    }
}
