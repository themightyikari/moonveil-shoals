//! Shore hunters. Each baked surface is in units of model height, +Z forward.
//! The two joints and their blend are assigned in bind space only once per LOD.
//! Attack clocks are supplied by the same state machine that computes contact.
use super::super::{Camera, Mesh};
use super::{Pose, HEIGHT};
use glam::{vec3, Mat3, Vec3};
use std::{
    f32::consts::{PI, TAU},
    sync::OnceLock,
};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const SKIN: f32 = 20.25;
const FIRE: f32 = 110.;
include!("art/storm.rs");
static RES: std::sync::LazyLock<[&[u8]; 27]> = std::sync::LazyLock::new(|| [
    crate::artwork::bytes(18),
    crate::artwork::bytes(17),
    crate::artwork::bytes(25),
    crate::artwork::bytes(27),
    crate::artwork::bytes(16),
    crate::artwork::bytes(19),
    crate::artwork::bytes(26),
    crate::artwork::bytes(28),
    crate::artwork::bytes(24),
    crate::artwork::bytes(21),
    crate::artwork::bytes(23),
    crate::artwork::bytes(20),
    crate::artwork::bytes(8),
    crate::artwork::bytes(10),
    crate::artwork::bytes(9),
    crate::artwork::bytes(15),
    crate::artwork::bytes(13),
    include_bytes!("art/zombie_ragged.mesh"),
    crate::artwork::bytes(12),
    crate::artwork::bytes(11),
    crate::artwork::bytes(22),
    crate::artwork::bytes(14),
    crate::artwork::bytes(31),
    crate::artwork::bytes(30),
    crate::artwork::bytes(33),
    crate::artwork::bytes(32),
    crate::artwork::bytes(29),
]);
struct Point {
    p: Vec3,
    n: Vec3,
    c: Vec3,
    a: usize,
    b: usize,
    w: f32,
    glow: bool,
}
struct Shape {
    v: Vec<Point>,
    i: Vec<u16>,
}
static FORMS: [OnceLock<[Shape; 3]>; 27] = [const { OnceLock::new() }; 27];
fn ramp(t: f32) -> f32 {
    let a = t.clamp(0., 1.);
    a * a * (3. - 2. * a)
}
fn rx(t: f32) -> Mat3 {
    Mat3::from_rotation_x(t)
}
fn ry(t: f32) -> Mat3 {
    Mat3::from_rotation_y(t)
}
fn rz(t: f32) -> Mat3 {
    Mat3::from_rotation_z(t)
}
fn joints(k: usize, p: Vec3) -> (usize, usize, f32) {
    let (x, y, z) = (p.x.abs(), p.y, p.z);
    let i = usize::from(p.x > 0.);
    match k {
        1 => {
            // Hinged tail and a separate pair of moving chelae.
            if (z < -0.347 || y > 0.61) && x < 0.20 && y > 0.428 {
                if y > 0.64 && z > -0.42 {
                    return (1, 2, ramp((z + 0.42) * 6.));
                }
                return (0, 1, ramp((y - 0.44) * 7.));
            }
            if z > 0.142 && y > 0.137 && x > 0.115 {
                return (0, 3 + i, ramp((z - 0.142) * 6.));
            }
            if z > 0.06 && y > 0.18 {
                return (0, 9 + i, ramp((x - 0.17) * 5.) * ramp((0.142 - z) * 13.));
            }
            let leg = if z < -0.27 {
                0
            } else if z < -0.10 {
                1
            } else {
                2
            };
            (
                0,
                5 + 2 * leg + i,
                ramp((x - 0.17) * 5.).max(ramp((0.25 - y) * 6.)),
            )
        }
        2 | 7 => {
            let cat = k == 2;
            let tail = if cat { -0.79 } else { -0.58 };
            if z < tail - 0.122 || (z < tail + 0.10 && y > 0.45) || z < tail && y > 0.255 {
                return (0, 2, ramp((tail + 0.10 - z) * 4.5));
            }
            if z > 0.38 && y > 0.46 {
                return (0, 1, ramp((z - 0.38) * 4.9) * ramp((y - 0.46) * 7.));
            }
            let leg = if z > 0. { 3 + i } else { 5 + i };
            let hip = ramp((0.63 - y) * 4.1) * ramp((z.abs() - 0.025) * 7.);
            if y < 0.33 && z.abs() > 0.12 {
                (leg, leg + 4, ramp((0.33 - y) * 7.))
            } else {
                (0, leg, hip)
            }
        }
        _ => {
            let golem = k == 3 || k == 6;
            if k == 4 && y > 0.58 && z < -0.035 && x > 0.158 {
                return (1, 8 + i, ramp((x - 0.158) * 5.));
            }
            if k == 0 && z < -0.098 && y > 0.67 && x < 0.18 {
                return (1, 1, 0.);
            }
            let (start, full, elbow, low, high) = match k {
                0 => (0.117, 0.207, 0.307, 0.642, 0.85),
                4 => (0.127, 0.218, 0.267, 0.399, 0.774),
                5 => (0.119, 0.223, 0.211, 0.302, 0.85),
                6 => (0.212, 0.367, 0.385, 0.397, 1.05),
                _ => (0.195, 0.321, 0.391, 0.288, 1.05),
            };
            if x > start
                && y > low
                && y < high
                && (!golem
                    || y > 0.61
                    || x > if k == 6 {
                        0.252
                    } else {
                        (0.27 - 0.73 * (y - 0.4)).max(0.206)
                    })
                && (k != 5 || y > 0.49 || x > 0.213)
            {
                let u = ramp((x - start) / (full - start)).max(if golem {
                    ramp((0.678 - y) * 10.) * ramp((x - 0.165) * 12.)
                } else {
                    0.
                });
                if golem && (u >= 0.999 || y < 0.605) {
                    return (2 + i, 4 + i, ramp((0.61 - y) * 5.8));
                }
                if (golem || x < elbow - 0.042) && u < 1. {
                    return (1, 2 + i, u);
                }
                return (2 + i, 4 + i, ramp((x - elbow + 0.042) / 0.084));
            }
            let rise = if golem { 0.54 } else { 0.51 };
            if y < rise {
                let w = ramp((rise - y) * 6.) * ramp((x - 0.018) * 22.);
                return (0, 6 + i, w);
            }
            (0, 1, ramp((y - rise) * 6.3))
        }
    }
}
fn shape(k: usize, lod: usize) -> &'static Shape {
    &FORMS[k].get_or_init(|| {
        let mut bytes = RES[k];
        let model=k;
        let k=match k {8=>0,9|11=>5,10=>4,k=>k};
        std::array::from_fn(|_| {
            let n = u32::from_le_bytes(bytes[0..4].try_into().unwrap()) as usize;
            let m = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
            let v: Vec<Point> = bytes[8..8 + 12 * n]
                .chunks_exact(12)
                .map(|r| {
                    let pos = |t: usize| i16::from_le_bytes([r[t], r[t + 1]]) as f32 / if model>=12 {14500.}else{20600.};
                    let mut p = vec3(pos(0), pos(2), pos(4));
                    let sn = |t: usize| r[t] as i8 as f32 / 127.;
                    let mut n = vec3(sn(6), sn(7), sn(8)).try_normalize().unwrap_or(Y);
                    if model >= 22 {
                        fit_handle(model - 22, &mut p, &mut n);
                    }
                    let rgb = vec3(r[9] as f32, r[10] as f32, r[11] as f32) / 255.;
                    let (a,b,w)=if model>=12{
                        let side=usize::from(p.x>0.);
                        if p.y>0.31 && p.x.abs()>0.125 && p.y<0.87{
                            let upper=ramp((p.x.abs()-0.125)*9.);
                            if upper<1.{(1,2+side,upper)}else{(2+side,4+side,ramp((p.x.abs()-0.236)*10.))}
                        }else{joints(0,p)}
                    }else if model>=8{
                        let side=usize::from(p.x>0.);
                        let x=p.x.abs();
                        let (inner,outer,elbow)=match model{
                            8=>(0.157,0.241,0.586),10=>(0.129,0.202,0.578),_=>(0.121,0.203,0.623)
                        };
                        if x>inner && p.y>0.33 && p.y<0.84 {
                            let blend=ramp((x-inner)/(outer-inner));
                            if blend<1. {(1,2+side,blend)}else{(2+side,4+side,ramp((elbow+0.049-p.y)/0.098))}
                        }else{joints(k,p)}
                    }else{joints(k,p)};
                    let glow = match k {
                        3 | 4 => rgb.z > 0.53 && rgb.z > rgb.x * 1.7 && rgb.y > 0.38,
                        6 => rgb.x > 0.89 && rgb.y > 0.48 && rgb.z < 0.24,
                        _ => false,
                    };
                    let c = if glow {
                        rgb * rgb * 1.55
                    } else {
                        let vivid = match k {
                            4 | 5 => 1.27,
                            0 | 7 => 1.15,
                            _ => 1.,
                        };
                        (rgb * rgb * 0.88 + rgb * 0.19) * vivid + Vec3::splat(0.004)
                    };
                    Point {
                        p,
                        n,
                        c,
                        a,
                        b,
                        w,
                        glow,
                    }
                })
                .collect();
            bytes = &bytes[8 + 12 * n..];
            let mut i: Vec<u16> = bytes[..m * 2]
                .chunks_exact(2)
                .map(|t| u16::from_le_bytes([t[0], t[1]]))
                .collect();
            bytes = &bytes[m * 2..];
            if model>=22{
                // Compression can collapse bevels. Orient retained faces against
                // the authored normals once, before attaching to a grip.
                let mut end=0;
                for t in (0..i.len()).step_by(3) {
                    let [a,b,c]=[i[t],i[t+1],i[t+2]].map(|j| &v[j as usize]);
                    let face=(b.p-a.p).cross(c.p-a.p);
                    if face.length_squared()<1e-15 {continue}
                    i[end]=i[t];
                    let mut pair=[i[t+1],i[t+2]];
                    if face.dot(a.n+b.n+c.n)<0.{pair.reverse()}
                    i[end+1..end+3].copy_from_slice(&pair);
                    end+=3;
                }
                i.truncate(end);
            }
            Shape { v, i }
        })
    })[lod]
}

#[derive(Copy, Clone)]
struct Joint {
    r: Mat3,
    t: Vec3,
}
impl Joint {
    const ID: Self = Self {
        r: Mat3::IDENTITY,
        t: Vec3::ZERO,
    };
    fn at(self, p: Vec3) -> Vec3 {
        self.t + self.r * p
    }
    fn compose(self, child: Self) -> Self {
        Self { r: self.r * child.r, t: self.at(child.t) }
    }
    fn bend(self, p: Vec3, r: Mat3) -> Self {
        Self {
            r: self.r * r,
            t: self.at(p - r * p),
        }
    }
    fn slide(mut self, d: Vec3) -> Self {
        self.t += d;
        self
    }
}
struct Rig {
    joint: [Joint; 12],
    k: usize,
    run: f32,
    prepare: f32,
    cast: f32,
    finish: f32,
    lift: f32,
    glow: f32,
}
impl Rig {
    fn new(a: &Pose) -> Self {
        let flying = a.swing > 0.;
        let resting = a.recovery > 0.;
        let contact = if a.contact > 0. { a.contact } else { 0.42 };
        let prepare = if resting {
            0.
        } else if flying {
            1. - ramp(a.swing / contact)
        } else {
            ramp(a.wind)
        };
        let cast = if resting {
            1. - ramp(a.recovery / 0.84)
        } else {
            ramp(a.swing / contact)
        };
        let finish = if resting {
            1. - ramp(a.recovery)
        } else {
            ramp((a.swing - contact) / (1. - contact))
        };
        let lift = if resting {
            0.
        } else {
            (a.swing * PI).sin().max(0.)
        };
        let glow = (a.wind * 0.87 + lift).clamp(0., 1.);
        let mut s = Self {
            joint: [Joint::ID; 12],
            k: a.kind,
            run: (a.speed * 0.43).clamp(0., 1.) * (1. - a.dead),
            prepare,
            cast,
            finish,
            lift,
            glow,
        };
        match a.kind {
            1 => s.scorpion(a),
            2 | 7 => s.hunter(a),
            _ => s.upright(a),
        }
        s.react(a);
        s
    }

    fn react(&mut self, a: &Pose) {
        if a.hurt <= 0. && a.stagger <= 0. && a.dead <= 0. { return; }
        let jolt = impact(a);
        let buckle = ramp((a.dead - 0.035) / 0.25);
        let slump = ramp((a.dead - 0.205) / 0.315);
        let sag = a.stagger + buckle;
        let x = a.impulse.x * jolt;
        let z = a.impulse.z * jolt;
        match self.k {
            1 => {
                self.joint[1] = self.joint[1].bend(vec3(0., 0.38, -0.57),
                    rx(-0.46 * jolt + 0.74 * buckle) * rz(0.66 * slump));
                self.joint[2] = self.joint[1].bend(vec3(0., 0.85, -0.37), rx(-0.69 * sag));
                for j in 3..11 {
                    let side = if j % 2 == 0 { 1. } else { -1. };
                    self.joint[j] = self.joint[j].bend(vec3(side * 0.17, 0.23, 0.),
                        rz(side * (0.15 * jolt + 0.89 * slump)) * ry(-side * 0.27 * buckle));
                }
            }
            2 | 7 => {
                self.joint[1] = self.joint[1].bend(vec3(0., 0.64, 0.42),
                    ry(0.48 * x) * rx(-0.35 * jolt + 0.51 * sag));
                self.joint[2] = self.joint[2].bend(vec3(0., 0.53, -0.64), rx(0.82 * sag));
                for j in 3..7 {
                    let sign = if j < 5 { 1. } else { -1. };
                    let hip = vec3(0., 0.49, 0.39 * sign);
                    let fold = rx(sign * (0.46 * sag + 0.23 * jolt));
                    self.joint[j] = self.joint[j].bend(hip, fold);
                    self.joint[j + 4] = self.joint[j + 4].bend(hip, fold)
                        .bend(hip - Y * 0.23, rx(-sign * 1.13 * sag));
                }
            }
            _ => {
                // The chest recoils before the hands catch up. A broken
                // guard stays folded until its actual recovery window.
                let trunk = rz(-0.34 * x + 0.09 * slump)
                    * ry(-0.46 * x) * rx(0.29 * z + 0.47 * sag - 0.35 * slump);
                let hip = Y * 0.485;
                for j in [1, 2, 3, 4, 5, 8, 9] {
                    self.joint[j] = Joint::ID.bend(hip, trunk).compose(self.joint[j]);
                }
                for i in 0..2 {
                    let side = i as f32 * 2. - 1.;
                    let arm = rz(side * (0.48 * jolt + 0.53 * slump)) *
                        rx(0.19 * sag - 0.55 * buckle + 0.27 * side * x);
                    for j in [2 + i, 4 + i] {
                        self.joint[j] = Joint::ID.bend(vec3(side * 0.15, 0.73, 0.), arm)
                            .compose(self.joint[j]);
                    }
                    let thigh = vec3(0.092 * side, 0.445, 0.);
                    self.joint[6 + i] = self.joint[6 + i].bend(thigh,
                        rx(-sag * (0.48 + 0.25 * side)) * rz(side * 0.26 * slump));
                }
            }
        }
    }

    fn upright(&mut self, a: &Pose) {
        let k = self.k;
        let golem = k == 3 || k == 6;
        let staff = k == 5;
        let pulse = (a.age * 2.4).sin();
        let (w, c, f) = (self.prepare, self.cast, self.finish);
        let r = self.run;
        let strike = a.attack;
        let shield = a.guard.max(if strike == 2 && !staff && !golem {
            w
        } else {
            0.
        });
        let sweeping = (!golem && strike == 0) || (k == 3 && strike == 1);
        let sling = (k == 3 && strike == 2) || (k == 6 && strike == 1);
        let stomp = k == 6 && strike == 2;
        let overhead = golem && !sweeping && !stomp && !sling;
        let twist = if sweeping {
            0.66 * w - 0.21 * c - 0.7 * f
        } else if strike == 1 && !golem {
            0.27 * w - 0.42 * c
        } else {
            0.
        };
        let brace = if golem { 0.03 } else { 0.015 };
        let crouch = brace * w + 0.015 * shield + 0.02 * f;
        let bounce = if staff {
            0.054 + 0.022 * pulse
        } else {
            0.017 * r * (a.gait * 2.).sin()
        };
        let weight = Joint::ID.slide(
            Y * (bounce - crouch)
                + X * (0.021 * r * a.gait.sin() + if stomp { 0.069 * w } else { 0. }),
        );
        self.joint[0] = weight;
        let incline = if overhead {
            0.65 * c - 0.42 * w
        } else if stomp {
            0.26 * c - 0.14 * w
        } else if staff {
            0.23 * c - 0.18 * w
        } else {
            0.22 * c - 0.17 * w
        };
        let trunk = weight.bend(
            Y * 0.495,
            ry(twist + 0.079 * r * a.gait.sin())
                * rx(incline + if a.style==13 {0.21+0.034*(a.age*2.3).sin()} else {0.03} + 0.09 * r - 0.22 * a.hurt + 0.016 * pulse),
        );
        self.joint[1] = trunk;
        for i in 0..2 {
            let s = 2. * i as f32 - 1.;
            let primary = i == 0;
            let reach = a.gait.sin() * s * r;
            let knee = (s * a.gait.cos()).max(0.) * r;
            let hip = if golem { 0.132 } else { 0.081 };
            let leg = weight
                .bend(vec3(s * hip, 0.435, 0.), rx(-0.38 * reach))
                .slide(Y * (knee * 0.062 - bounce * (1. - 0.8 * knee) + crouch * 0.95));
            self.joint[6 + i] = if stomp && primary {
                leg.bend(vec3(s * hip, 0.405, 0.), rx(-0.76 * w))
                    .slide(Y * (0.13 * w))
            } else if staff {
                leg.slide(Y * bounce)
            } else {
                leg
            };
            let (sx, sy, ex, ey) = match a.style{
                1=>(0.179,0.733,0.286,0.586),
                2|4=>(0.128,0.72,0.222,0.623),
                3=>(0.15,0.706,0.228,0.578),
                _=>match k {
                0 => (0.151, 0.759, 0.307, 0.748),
                4 => (0.148, 0.702, 0.272, 0.564),
                5 => (0.116, 0.69, 0.212, 0.571),
                6 => (0.25, 0.79, 0.382, 0.64),
                _ => (0.21, 0.763, 0.386, 0.587),}
            };
            let sh = vec3(s * sx, sy, -0.016);
            let el = vec3(s * ex, ey, if golem { 0.022 } else { 0. });
            let (up, across, flex) = if overhead {
                (1.92 * w + 0.91 * c - 0.51 * f, 0.24 * c, 0.43 + 0.45 * w)
            } else if stomp {
                (0.62 * w - 0.24 * c, -0.41 * w, 0.22 + 0.29 * w)
            } else if staff && strike == 2 {
                (
                    1.95 * w + 0.93 * c + 0.36 * f,
                    -0.34 * w + 0.17 * c,
                    0.26 + 0.51 * w,
                )
            } else if primary {
                if sling {
                    (
                        2.05 * w + 1.10 * c - 0.61 * f,
                        -0.05 * w + 0.45 * c,
                        0.29 + 0.46 * w,
                    )
                } else if staff && strike == 1 {
                    (
                        0.31 * w + 1.63 * c - 0.38 * f,
                        0.48 * w + 0.18 * c,
                        0.32 + 1.57 * w,
                    )
                } else if sweeping {
                    (
                        1.31 * w + 1.32 * c - 0.54 * f,
                        -0.82 * w + 0.27 * c + 0.81 * f,
                        0.27 + 0.52 * w,
                    )
                } else {
                    (
                        0.36 * w + 1.61 * c - 0.28 * f,
                        -0.24 * w + 0.35 * c,
                        0.28 + 0.67 * w,
                    )
                }
            } else if golem {
                (0.44 * w + 0.26 * c, 0.24 * c, 0.24 + 0.54 * w)
            } else {
                (
                    0.49 * shield - 0.26 * c,
                    0.58 * shield,
                    0.38 + 0.72 * shield,
                )
            };
            if a.style==13{
                // Long, outstretched bind pose. Lead with a dragging arm, then
                // rotate the shoulder toward the victim on the rush.
                let lead=if strike==1||primary!=(strike==2){1.}else{0.26};
                let drag=if primary{0.89}else{1.19};
                let sway=0.18*reach+0.09*(a.age*2.8+3.*s).sin();
                let rake=if strike==1{0.58*w+0.81*c}else{-0.36*w+0.99*c-0.21*f};
                let advance=ry(-s*(0.21+lead*rake))*rx(-drag-sway+0.31*w-0.36*c)
                    *rz(-s*(1.4-0.31*w*lead));
                let wrist=rx(-0.14-0.22*sway-0.32*w)*ry(-s*(0.19+0.17*c));
                self.joint[2+i]=trunk.bend(sh,advance);
                self.joint[4+i]=trunk.bend(el,wrist).bend(sh,advance);
                continue
            }
            let rest = if a.style==1||a.style==3 { 0.145 }else if k == 0 {
                1.17
            } else if golem {
                0.26
            } else {
                0.43
            };
            let bend = if primary && !golem { 0.23 } else { 0.05 };
            let tilt = rest - 0.19 * (up.abs().min(1.));
            let drive =
                ry(-s * across) * rx(-up - bend + 0.23 * reach + 0.041 * pulse) * rz(-s * tilt);
            self.joint[2 + i] = trunk.bend(sh, drive);
            self.joint[4 + i] = trunk
                .bend(el, rz(s * tilt) * rx(-flex) * rz(-s * tilt))
                .bend(sh, drive);
            if k == 4 {
                let spread = 0.22 * (a.age * 2.47).sin() + 0.62 * w - 0.48 * c;
                self.joint[8 + i] =
                    trunk.bend(vec3(s * 0.15, 0.68, -0.093), ry(s * (0.26 + spread)));
            }
        }
    }
    fn hunter(&mut self, a: &Pose) {
        let (w, c, f) = (self.prepare, self.cast, self.finish);
        let cat = self.k == 2;
        let leap = a.attack == 1;
        let swipe = a.attack == 0 && cat;
        let pull = if leap { 0.105 * w } else { 0.067 * w } + 0.082 * a.guard;
        let height = if leap { 0.38 * self.lift } else { 0.014 * c };
        let pace = self.run * (1. - height * 2.);
        let sway = if swipe {
            0.48 * w - 0.28 * c - 0.42 * f
        } else if a.attack == 2 && !cat {
            0.37 * w - 0.13 * c
        } else {
            0.
        };
        let lift = 0.012 * (2. * a.gait).cos() * pace + 0.006 * (a.age * 3.4).sin();
        let root = Joint::ID.slide(Y * (height + lift - pull));
        let spine = root.bend(
            Y * 0.56,
            ry(sway) * rx(-0.086 * w + 0.09 * c - 0.17 * a.hurt + 0.038 * pace * a.gait.sin()),
        );
        self.joint[0] = spine;
        let nod = if leap {
            0.31 * c
        } else if swipe {
            -0.18 * w + 0.12 * c
        } else {
            -0.36 * w + 0.48 * c + 0.14 * f
        };
        self.joint[1] = spine.bend(
            vec3(0., 0.66, 0.43),
            rx(nod - 0.22 * a.guard) * ry((1. - self.glow) * 0.089 * (a.age * 2.2).sin()),
        );
        self.joint[2] = spine.bend(
            vec3(0., 0.56, if cat { -0.74 } else { -0.58 }),
            ry(0.46 * (a.age * 3.2 + a.gait * 0.25).sin()) * rx(0.13 + 0.21 * w - 0.48 * a.guard),
        );
        for i in 0..4 {
            let s = if i % 2 == 0 { -1. } else { 1. };
            let fore = i < 2;
            let q = if fore { 1. } else { -1. };
            let run = a.gait.sin() * pace * s * q;
            let step = (a.gait.cos() * s * q).max(0.) * pace;
            let p = vec3(s * 0.156, 0.49, if fore { 0.357 } else { -0.435 });
            let raise = if leap {
                q * 0.92 * self.lift
            } else if swipe && i == 0 {
                1.57 * w + 1.08 * c - 0.72 * f
            } else {
                0.
            };
            let shoulder = spine
                .bend(p, rx(-run * 0.55 - raise))
                .slide(Y * (pull - lift + 0.084 * step));
            self.joint[3 + i] = shoulder;
            self.joint[7 + i] = shoulder.bend(
                p - Y * 0.24,
                rx(q * (step * 0.65 + 0.27 * w) - 0.21 * raise),
            );
        }
    }
    fn scorpion(&mut self, a: &Pose) {
        let (w, c, f) = (self.prepare, self.cast, self.finish);
        let sting = a.attack == 1;
        let spit = a.attack == 2;
        let lash = if sting {
            1.18 * c - 0.26 * f - 0.32 * w
        } else {
            0.11 * (a.age * 2.8).sin() + 0.26 * w
        };
        let lift = if spit {
            -0.64 * w - 0.26 * c
        } else {
            -0.12 * w + 0.08 * c
        };
        let root = Joint::ID
            .bend(vec3(0., 0.33, -0.23), rx(lift - 0.16 * a.hurt))
            .slide(Y * (a.gait * 2.).sin() * 0.02 * self.run);
        self.joint[0] = root;
        self.joint[1] = root.bend(
            vec3(0., 0.38, -0.57),
            rx(lash) * rz(0.18 * (a.age * 1.7).sin() * (1. - self.glow)),
        );
        self.joint[2] = self.joint[1].bend(vec3(0., 0.9, -0.35), rx(-0.43 * lash));
        for i in 0..2 {
            let sign = i as f32 * 2. - 1.;
            let reach = if sting {
                0.35 * w + 0.28 * c
            } else if spit {
                -0.51 * w + 0.27 * c
            } else {
                0.79 * w - 0.44 * c + 0.29 * f
            };
            self.joint[3 + i] = root.bend(
                vec3(sign * 0.186, 0.288, 0.118),
                ry(sign * reach) * rx(-0.46 * w + 0.14 * c + 0.084 * sign * a.gait.cos()),
            );
            for j in 0..3 {
                let phase = a.gait + PI * (j + i) as f32;
                self.joint[5 + 2 * j + i] = Joint::ID.slide(
                    vec3(
                        sign * 0.04 * phase.cos(),
                        0.09 * phase.sin().max(0.),
                        0.084 * phase.cos(),
                    ) * self.run,
                )
            }
        }
    }
}

// Hand equipment is attached to the wrist after skinning, so its hilt follows
// the guard, the lunge and the recovery. Local coordinates are in body heights.
struct Outfit<'a> {
    mesh: &'a mut Mesh,
    root: Joint,
    h: f32,
}
impl Outfit<'_> {
    fn pin(&mut self, p: Vec3, n: Vec3, c: Vec3, mat: f32) -> u32 {
        self.mesh
            .v(self.root.at(self.h * p), self.root.r * n, c, mat, 1.)
    }
    fn shaft(&mut self, a: Vec3, b: Vec3, r: f32, t: f32, color: Vec3, mat: f32) {
        let dir = (b - a).normalize_or_zero();
        if dir.length_squared() < 0.9 {
            return;
        }
        let u = dir.any_orthonormal_vector();
        let v = dir.cross(u);
        let start = self.mesh.vtx.len() as u32;
        for k in 0..8 {
            let (si, co) = (k as f32 * TAU / 8.).sin_cos();
            let n = u * co + v * si;
            let normal = (n * a.distance(b) + dir * (r - t)).normalize_or_zero();
            self.pin(a + n * r, normal, color, mat);
            self.pin(b + n * t, normal, color, mat);
            let i = start + 2 * k;
            let j = start + (2 * k + 2) % 16;
            self.mesh.quad(i, j, j + 1, i + 1)
        }
    }
    fn crystal(&mut self, p: Vec3, r: f32, dir: Vec3, c: Vec3) {
        self.shaft(p - dir * r * 1.53, p, 0., r, c, FIRE);
        self.shaft(p, p + dir * r * 1.61, r, 0., c, FIRE);
    }
    fn arm(&mut self, a: &Pose, rig: &Rig) {
        let k = a.kind;
        let mut hand = rig.joint[4].at(match a.style {
            1=>vec3(-0.298,0.441,0.036),
            2=>vec3(-0.305,0.563,0.127),
            3=>vec3(-0.247,0.431,0.041),
            4=>vec3(-0.277,0.541,0.095),
            _=>match k {
            0 => vec3(-0.422, 0.748, 0.001),
            4 => vec3(-0.347, 0.484, 0.136),
            _ => vec3(-0.282, 0.439, 0.031),}
        });
        let bone = k == 4;
        let staff = k == 5;
        let glow = match k {
            0 => vec3(1.2, 0.48, 0.09),
            4 => vec3(0.07, 1.1, 1.55),
            _ => vec3(0.91, 0.23, 1.68),
        } * (0.47 + 1.26 * rig.glow);
        let bronze = vec3(0.56, 0.249, 0.058);
        let steel = vec3(0.24, 0.32, 0.39);
        let leather = vec3(0.107, 0.046, 0.019);
        let (w, c, f) = (rig.prepare, rig.cast, rig.finish);
        let spin = if a.attack == 0 {
            -1.38 * w + 0.28 * c + 1.09 * f
        } else {
            0.11 * c
        };
        let pitch = if staff {
            0.085
                + if a.attack == 0 {
                    -0.37 * w + 1.38 * c
                } else if a.attack == 1 {
                    0.13 * w + 0.93 * c
                } else {
                    0.05 * w + 0.28 * c
                }
        } else {
            0.84 - 0.48 * w + 0.88 * c + 0.33 * f
        };
        let base = ry(spin) * rx(pitch) * rz(0.17 - 0.13 * c);
        let dir = base * Y;
        let edge = base * Z;
        let width = base * X;
        if staff {
            let bottom = hand - dir * (0.393f32.min((hand.y - 0.03).max(0.12)));
            let top = hand + dir * 0.49;
            self.shaft(bottom, top, 0.012, 0.018, leather, SKIN);
            self.shaft(
                bottom - dir * 0.025,
                bottom + dir * 0.043,
                0.003,
                0.018,
                bronze,
                SKIN,
            );
            self.shaft(top - dir * 0.083, top, 0.011, 0.043, bronze, SKIN);
            self.crystal(top + dir * 0.059, 0.039, dir, glow);
            for s in [-1., 1.] {
                let q = top + dir * 0.055 + width * 0.075 * s;
                self.shaft(top, q, 0.021, 0.012, bronze, SKIN);
                self.shaft(
                    q,
                    top + dir * 0.138 + width * 0.03 * s,
                    0.015,
                    0.,
                    bronze,
                    SKIN,
                );
            }
            return;
        }
        hand += Z * 0.017;
        self.shaft(
            hand - dir * 0.079,
            hand + dir * 0.11,
            0.015,
            0.013,
            leather,
            SKIN,
        );
        self.crystal(hand - dir * 0.081, 0.016, dir, glow);
        let guard = hand + dir * 0.074;
        self.shaft(
            guard - edge * 0.075,
            guard + edge * 0.073,
            0.011,
            0.014,
            bronze,
            SKIN,
        );
        let l = if bone { 0.51 } else { 0.432 };
        let mut prev = guard;
        for i in 1..=8 {
            let u = i as f32 / 8.;
            let taper = if i == 8 {
                0.001
            } else if bone {
                0.038 + 0.014 * (u * PI).sin()
            } else {
                0.026
            };
            let tip = guard + dir * l * u + edge * (if bone { -0.066 } else { 0.086 }) * u * u;
            self.shaft(
                prev,
                tip,
                if bone { 0.036 } else { 0.021 },
                taper,
                steel,
                SKIN,
            );
            let c = if bone { glow } else { vec3(0.81, 0.89, 1.) };
            self.shaft(
                prev - edge * 0.028,
                tip - edge * taper,
                0.004,
                0.004,
                c,
                if bone { FIRE } else { SKIN },
            );
            if bone && i % 2 == 0 && i < 8 {
                self.shaft(
                    tip + edge * 0.016,
                    tip + edge * 0.061 - dir * 0.034,
                    0.023,
                    0.,
                    bronze,
                    SKIN,
                );
            }
            prev = tip;
        }
        let palm = rig.joint[5].at(if a.style==1 {vec3(0.321,0.44,0.033)}else if a.style==3{vec3(0.25,0.431,0.041)}else if bone {
            vec3(0.347, 0.484, 0.136)
        } else {
            vec3(0.422, 0.748, 0.001)
        });
        let boss = palm + Z * 0.098;
        self.shaft(
            palm,
            boss,
            0.131,
            0.11,
            if bone { steel } else { leather },
            SKIN,
        );
        self.shaft(
            boss - Z * 0.009,
            boss + Z * 0.008,
            0.123,
            0.112,
            bronze,
            SKIN,
        );
        self.shaft(
            boss + Z * 0.008,
            boss + Z * 0.055,
            0.108,
            0.001,
            steel * 0.37,
            SKIN,
        );
        for j in 0..8 {
            let (sn, co) = (TAU * j as f32 / 8.).sin_cos();
            let pin = boss + (X * co + Y * sn) * 0.094 + Z * 0.017;
            self.crystal(
                pin,
                0.007,
                Z,
                if a.guard > 0.2 {
                    vec3(0.06, 0.93, 1.63)
                } else {
                    glow
                },
            );
        }
        self.crystal(
            boss + Z * 0.061,
            0.034,
            Z,
            if a.guard > 0.2 {
                vec3(0.06, 0.93, 1.63)
            } else {
                glow
            },
        );
    }
}
pub(super) fn draw(m: &mut Mesh, c: Camera, a: Pose) {
    let k = a.kind;
    let d = c.eye.distance(a.p);
    let lod = if d < 7.9 {
        0
    } else if d < 17. {
        1
    } else {
        2
    };
    if (8..=10).contains(&a.style){wyrm(m,&a,lod);return}
    let model = shape(if a.style>=11 {a.style as usize+4}else if (1..=4).contains(&a.style){7+a.style as usize}else{k},lod);
    let rig = Rig::new(&a);
    let h = HEIGHT[k]*match a.style {1|3=>1.12,11=>1.17,12=>0.87,13=>0.99,14=>1.08,15=>1.03,16=>1.16,17=>1.34,5=>1.27,6=>1.10,7=>1.19,2|4=>0.88,_=>1.};
    let topple = ramp((a.dead - 0.15) / 0.39);
    let collapse = ramp((a.dead - 0.78) / 0.22);
    let react = impact(&a);
    let tilt = if matches!(k, 1 | 2 | 7) { 0.19 } else if a.impulse.z > 0. { 1.44 } else { -1.57 };
    let side = if a.impulse.x < 0. { 1. } else { -1. };
    let fall = topple - (PI * ramp((a.dead - 0.54) / 0.13)).sin() * 0.053;
    let rot = ry(a.yaw)
        * rz(if matches!(k, 1 | 2 | 7) {
            side * fall * 1.61
        } else {
            side * 0.24 * fall - 0.081 * react * a.impulse.x
        })
        * rx(tilt * fall + react * 0.087 * a.impulse.z);
    let offset = if a.style==11{(0.32+0.18*(a.age*2.51).sin()) * (1. - topple)}else{0.};
    let root = Joint {
        r: rot,
        t: a.p + Y * offset + ry(a.yaw) * a.impulse * (h * (0.083 * react + 0.16 * topple)),
    };
    let base = m.vtx.len() as u32;
    m.vtx.reserve(model.v.len());
    m.idx.reserve(model.i.len());
    let glow = rig.glow * Vec3::new(0.17, 0.035, 0.005);
    let flash = ramp((a.hurt - 0.48) / 0.52) * vec3(0.69, 0.173, 0.064);
    for v in &model.v {
        let left = rig.joint[v.a];
        let right = rig.joint[v.b];
        let pos = left.at(v.p).lerp(right.at(v.p), v.w);
        let n = (left.r * v.n)
            .lerp(right.r * v.n, v.w)
            .try_normalize()
            .unwrap_or(v.n);
        let tint = if v.glow {
            v.c * (1. + rig.glow * 0.88)
        } else {
            v.c + glow * (v.p.y * 0.73)
        };
        m.v(
            root.at(pos * h),
            rot * n,
            tint * (1. - collapse) * match a.style {11=>vec3(1.25,2.45,3.7),14=>vec3(1.2,1.75,2.34),6=>vec3(2.1,1.64,0.91),7=>vec3(0.76,2.25,3.45),5=>vec3(2.9,1.9,1.45), 2=>vec3(1.65,1.23,1.),3|4=>vec3(1.47,1.35,1.85),1=>vec3(1.24,1.46,1.15),_=>Vec3::ONE}+ flash,
            if v.glow { FIRE } else { SKIN },
            1.,
        );
    }
    m.idx.extend(model.i.iter().map(|&j| base + j as u32));
    let skin_end = m.vtx.len();
    if lod < 2 && matches!(k, 0 | 4 | 5) && a.style<11 {
        Outfit { mesh: m, root, h }.arm(&a, &rig)
    }
    if a.dead > 0. {
        // Let the lowest body point set the floor, independent of a long staff.
        let floor = m.vtx[base as usize..skin_end].iter()
            .map(|v| v.p[1]).fold(f32::INFINITY, f32::min);
        let shift = (a.p.y - floor) * ramp(a.dead / 0.25);
        for v in &mut m.vtx[base as usize..] {
            let y = v.p[1] + shift;
            v.p[1] = y.max(a.p.y - 0.02) - h * 1.12 * collapse;
        }
    }
}

fn impact(a: &Pose) -> f32 {
    ramp((1. - a.hurt) / 0.21) * ramp(a.hurt / 0.74)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attack_contact_guard_break_and_fall_are_articulated() {
        let c = Camera::new();
        for kind in 0..8 {
            let base = Pose { kind, impulse: vec3(0.46, 0., -0.89), p: c.eye,
                contact: 0.32, ..Default::default() };
            let contact = Rig::new(&Pose { swing: 0.32, ..base });
            assert_eq!(contact.cast, 1.);
            assert_eq!(contact.prepare, 0.);
            let mut last: Option<Vec<Vec3>> = None;
            for pose in [
                Pose { wind: 0.92, ..base },
                Pose { swing: 0.32, ..base },
                Pose { recovery: 0.71, ..base },
                Pose { guard: 1., ..base },
                Pose { hurt: 0.77, ..base },
                Pose { stagger: 0.86, ..base },
                Pose { dead: 0.31, ..base },
                Pose { dead: 0.72, ..base },
            ] {
                let mut m = Mesh::default();
                draw(&mut m, c, pose);
                let p: Vec<_> = m.vtx.iter().map(|v| Vec3::from(v.p) - base.p).collect();
                assert!(p.iter().all(|v| v.is_finite()));
                assert!(m.idx.iter().all(|&j| (j as usize) < p.len()));
                if let Some(prior) = last {
                    assert!(p.iter().zip(prior).any(|(a,b)| a.distance(b) > 0.02), "kind {kind}");
                }
                if pose.dead > 0.5 {
                    let low = p.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
                    assert!((-0.025..0.025).contains(&low));
                }
                last = Some(p);
            }
        }
    }
    #[test]
    fn skins_cover_all_lods_and_moves() {
        for model in 0..12 {
            let (k,style)=match model{8=>(0,1),9=>(5,2),10=>(4,3),11=>(5,4),k=>(k,0)};
            let mut n = usize::MAX;
            for l in 0..3 {
                let s = shape(model, l);
                assert!(s.v.len() < n && s.i.len() % 3 == 0 && !s.i.is_empty());
                assert!(s.i.iter().all(|&j| (j as usize) < s.v.len()));
                n = s.v.len();
                for attack in 0..3 {
                    let wind = Rig::new(&Pose {
                        kind: k,style,
                        wind: 1.,
                        attack,
                        ..Default::default()
                    });
                    let hit = Rig::new(&Pose {
                        kind: k,style,
                        swing: 0.45,
                        attack,
                        ..Default::default()
                    });
                    let mut moved = 0.;
                    for v in &s.v {
                        let pose =
                            |rig: &Rig| rig.joint[v.a].at(v.p).lerp(rig.joint[v.b].at(v.p), v.w);
                        assert!(v.n.is_normalized() && v.c.is_finite());
                        let dist = pose(&wind).distance(pose(&hit));
                        assert!(dist.is_finite());
                        moved += dist;
                    }
                    assert!(moved > 0.009 * s.v.len() as f32, "{k} {attack} {l}");
                }
            }
        }
    }
}
