//! Job phases drive the pose, the contact points and the held objects
//! together. Nothing here advances a clock or stores per-frame state.
use super::{limbs::Grip, station::*, *};
use crate::island::campart::Art;
use std::f32::consts::{FRAC_PI_2, TAU};

const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const PALM_REACH: f32 = 0.058;

pub(super) enum Task {
    Hammer {
        lift: f32,
        age: f32,
    },
    Bake {
        press: f32,
        slide: f32,
        crust: f32,
        hold: f32,
        raise: f32,
        rack: f32,
        second: bool,
        release: f32,
    },
    Trade {
        buying: bool,
        bread: bool,
        time: f32,
        cash: f32,
        goods: f32,
    },
    Other,
}

fn window(t: f32, start: f32, end: f32, fade: f32) -> f32 {
    smooth((t - start) / fade) * smooth((end - t) / fade)
}

impl Task {
    pub fn new(role: usize, actor: &Pose) -> Self {
        if actor.trade > 0. {
            let time = actor.trade_t;
            return Self::Trade {
                buying: actor.buying,
                bread: actor.trade_bread,
                time,
                cash: window(time, 0.40, 2.88, 0.83),
                goods: window(time, 2.66, 5.53, 0.96),
            };
        }
        if actor.work <= 0. {
            return Self::Other;
        }
        match role {
            2 => {
                // Three blows, then a pause to check the hot billet.
                let t = actor.work_t.rem_euclid(4.5);
                let beat = t.min(3.299).rem_euclid(1.1);
                let age = beat - 0.88;
                let raise = smooth((beat - 0.09) / 0.55);
                let blow = smooth((beat - 0.656) / 0.224);
                let rebound = window(beat, 0.88, 1.10, 0.11);
                let inspect = window(t, 3.3, 4.5, 0.4);
                Self::Hammer {
                    lift: raise * (1. - blow) + 0.106 * rebound + 0.24 * inspect,
                    age: if t < 3.3 { age } else { t - 3.08 },
                }
            }
            6 => {
                // Press and fold, slide the tray into the oven, pull it out
                // after the crust browns, then lift the loaf for inspection.
                let t = actor.work_t.min(17.999).rem_euclid(9.);
                Self::Bake {
                    press: (0.5 - 0.5 * (t * TAU).cos()) * window(t, 0.25, 3.1, 0.32),
                    slide: window(t, 3.56, 7.17, 0.92),
                    crust: smooth((t - 4.47) / 1.71),
                    hold: window(t, 3.02, 7.65, 0.47),
                    raise: window(t, 7.57, 8.76, 0.36),
                    rack: smooth((t - 7.99) / 0.43),
                    second: actor.work_t >= 9.,
                    release: smooth((t - 8.74) / 0.26),
                }
            }
            _ => Self::Other,
        }
    }

    pub fn effort(&self, ordinary: f32) -> f32 {
        match *self {
            Self::Hammer { lift, .. } => 1. - lift,
            Self::Bake { press, slide, .. } => press + slide,
            Self::Trade { cash, goods, .. } => cash + goods,
            Self::Other => ordinary,
        }
    }

    pub fn grips(&self) -> Option<[Grip; 2]> {
        if matches!(self, Self::Other) {
            return None;
        }
        Some([-1., 1.].map(|side| match *self {
            Self::Hammer { lift, .. } if side > 0. => Grip {
                at: hammer_grip(lift),
                fingers: hammer_axes(lift).y_axis,
                palm: -X,
                curl: 1.,
            },
            Self::Hammer { lift, .. } => Grip {
                at: vec3(-0.216, ANVIL + 0.058 + lift * 0.014, 0.366),
                fingers: Y,
                palm: X,
                curl: 1.,
            },
            Self::Bake {
                press,
                slide,
                crust,
                hold,
                raise,
                rack,
                second,
                release,
            } => {
                let toward = if second { -1. } else { 1. };
                let loaf = loaf_bottom(press, slide, raise, rack * toward);
                let knead = loaf + vec3(side * 0.075, 0.153 - press * 0.058, -0.029);
                let lift = loaf + vec3(side * 0.147, 0.054, -0.023);
                // The near hand guides the loaf onto the cooling board as
                // the other releases it, so neither arm crosses the body.
                let finish = if side == toward {
                    loaf + vec3(0., 0.056, -0.119)
                } else {
                    vec3(side * 0.144, 1.113, 0.299)
                };
                let ready = vec3(side * 0.075, BOARD + 0.174, 0.446);
                let palm = knead
                    .lerp(lift, crust)
                    .lerp(finish, rack)
                    .lerp(ready, release);
                Grip {
                    at: palm.lerp(tray_grip(side, slide), hold),
                    fingers: Z,
                    palm: (-Y)
                        .lerp(-X * side, crust.max(hold) * (1. - release))
                        .normalize(),
                    curl: 0.12 + hold * 0.78,
                }
            }
            Self::Trade {
                buying,
                cash,
                goods,
                ..
            } => {
                let coin = buying == (side > 0.);
                let reach = if coin { cash } else { goods };
                let pay = coin && buying;
                let present = vec3(
                    side * 0.147,
                    if pay { 1.098 } else { 1.074 },
                    market::REACH * 0.5 - PALM_REACH,
                );
                Grip {
                    at: vec3(side * 0.202, 0.938, 0.292).lerp(present, reach),
                    fingers: Z,
                    palm: if pay { -Y } else { Y },
                    curl: if pay { 0.63 } else { 0.05 },
                }
            }
            Self::Other => unreachable!(),
        }))
    }

    pub fn draw(&self, m: &mut Mesh, arms: &limbs::Rig, left: Vec3, hand: Vec3) {
        let start = m.vtx.len();
        let local = |p: Vec3| arms.frame.transpose() * (p - arms.origin);
        let (left, hand) = (local(left), local(hand));
        let mut a = Art { m, fine: arms.near };
        match *self {
            Self::Hammer { lift, age } => hammer(&mut a, left, hand, lift, age, arms.work),
            Self::Bake {
                press,
                slide,
                crust,
                raise,
                rack,
                second,
                ..
            } => {
                let tray = vec3(0., BOARD + 0.011, 0.475 + slide * 0.656);
                block(&mut a, tray, vec3(0.528, 0.019, 0.325), STEEL, 106.);
                for s in [-1., 1.] {
                    let end = tray + vec3(s * 0.242, 0.04, 0.);
                    let grip = tray_grip(s, slide);
                    a.rod(grip, end + Z * 0.064, 0.015, IRON, 106.);
                    a.rod(grip - Z * 0.109, grip + Z * 0.096, 0.021, OAK, 113.);
                    a.rod(end - Y * 0.04, end, 0.022, IRON, 106.);
                }
                let rack = if second { -rack } else { rack };
                let p = loaf_bottom(press, slide, raise, rack);
                bread(&mut a, p, press, crust, rack);
                if second {
                    bread(&mut a, loaf_bottom(0., 0., 0., 1.), 0., 1., 1.);
                }
            }
            Self::Trade {
                buying,
                bread: loaf,
                time,
                ..
            } => {
                // Each item belongs to exactly one hand throughout the
                // exchange. The meeting point is halfway between them.
                if buying == (time < 1.65) {
                    let p = if buying {
                        hand - Y * 0.012
                    } else {
                        left + Y * 0.012
                    };
                    let p = p + Z * PALM_REACH;
                    a.rod(p - Y * 0.012, p + Y * 0.012, 0.046, BRASS * 1.43, 106.);
                    a.hoop(p + Y * 0.013, Y, 0.034, 0.004, BRASS, 106.);
                }
                if buying == (time >= market::HANDOFF) {
                    let p = (if buying { left } else { hand }) + Z * PALM_REACH;
                    if loaf {
                        bread(&mut a, p, 0., 1., 0.);
                    } else {
                        let box_centre = p + Y * 0.067;
                        block(
                            &mut a,
                            box_centre,
                            vec3(0.215, 0.134, 0.163),
                            OAK * 1.48,
                            113.,
                        );
                        block(&mut a, box_centre, vec3(0.026, 0.137, 0.166), BRASS, 113.);
                        block(&mut a, box_centre, vec3(0.219, 0.138, 0.024), BRASS, 113.);
                    }
                }
            }
            Self::Other => return,
        }
        place(m, start, arms.origin, arms.frame);
    }
}

const HEAD: f32 = 0.099;
const HANDLE: f32 = 0.294;
const IMPACT: Vec3 = vec3(0.112, ANVIL + 0.042, 0.633);
fn hammer_grip(lift: f32) -> Vec3 {
    (IMPACT + Y * HEAD - Z * HANDLE).lerp(vec3(0.346, 1.611, 0.185), lift)
}
fn hammer_axes(lift: f32) -> Mat3 {
    Mat3::from_rotation_x(-lift * FRAC_PI_2)
}

fn hammer(a: &mut Art, left: Vec3, hand: Vec3, lift: f32, age: f32, work: f32) {
    let axes = hammer_axes(lift);
    let shaft = axes.z_axis;
    let head = hand + shaft * HANDLE;
    a.rod(hand - shaft * 0.12, head, 0.022, OAK, 113.);
    a.rod(head - shaft * 0.102, head, 0.027, BRASS, 106.);
    a.lathe(
        head,
        axes.y_axis,
        &[
            (-HEAD, 0.053),
            (-0.078, 0.058),
            (-0.047, 0.044),
            (0.051, 0.053),
            (0.109, 0.022),
        ],
        8,
        STEEL,
        106.,
        true,
    );
    let hot = IMPACT - vec3(0.086, 0.021, 0.);
    block(
        a,
        hot,
        vec3(0.28, 0.042, 0.066),
        vec3(3.34, 0.76, 0.124),
        110.,
    );
    let end = hot - X * 0.113;
    let hinge = left.lerp(end, 0.61);
    for s in [-1., 1.] {
        a.rod(left + Y * s * 0.019, hinge, 0.01, IRON, 106.);
        a.rod(hinge, end - Y * s * 0.026, 0.014, STEEL, 106.);
    }
    if work > 0.99 && (0.0..0.218).contains(&age) {
        for i in 0..8 {
            let angle = i as f32 * 2.4;
            let velocity = vec3(angle.cos(), 1.41 + 0.52 * angle.sin(), angle.sin()) * 1.17;
            let p = IMPACT + velocity * age - Y * 5.8 * age * age;
            a.rod(
                p,
                p + velocity * 0.024,
                0.006 * (1. - age / 0.23),
                vec3(3.7, 1.26, 0.15),
                110.,
            );
        }
    }
}

fn tray_grip(side: f32, slide: f32) -> Vec3 {
    vec3(side * 0.242, BOARD + 0.051, 0.346 + 0.212 * slide)
}

fn loaf_bottom(press: f32, slide: f32, raise: f32, rack: f32) -> Vec3 {
    vec3(
        rack * 0.362,
        BOARD + 0.021 * (1. - rack.abs()) + raise * 0.218,
        0.475 + press * 0.046 + slide * 0.656 - raise * 0.093,
    )
}

fn bread(a: &mut Art, bottom: Vec3, press: f32, crust: f32, rack: f32) {
    let start = a.m.vtx.len();
    let color = vec3(0.93, 0.78, 0.53).lerp(vec3(0.74, 0.318, 0.059), crust);
    let radius = 0.079 - press * 0.027;
    let p = Y * radius;
    let width = 0.164 + press * 0.034;
    a.bead(p, X, width, radius, color, 113.);
    if crust > 0.01 {
        for i in -1..=1 {
            let point = p + X * (i as f32 * 0.068) + Y * radius * (0.95 - 0.078 * (i * i) as f32);
            a.bead(
                point,
                (Z + X * 0.39).normalize(),
                0.042,
                0.011 * crust,
                color * 1.65,
                113.,
            );
        }
    }
    place(a.m, start, bottom, Mat3::from_rotation_y(rack * FRAC_PI_2));
}
