//! The forge lip and the trough in plans/rooms.rs are 1.26 m in front of
//! the worker. All surfaces and their moving props share the worker's axes.
use super::*;
use crate::island::campart::Art;
use std::f32::consts::PI;

pub(super) const IRON: Vec3 = vec3(0.16, 0.18, 0.21);
pub(super) const STEEL: Vec3 = vec3(0.48, 0.52, 0.56);
pub(super) const OAK: Vec3 = vec3(0.47, 0.22, 0.074);
pub(super) const BRASS: Vec3 = vec3(0.89, 0.54, 0.14);
pub(super) const ANVIL: f32 = 1.173;
pub(super) const BOARD: f32 = 0.968;
pub(super) const MOUTH: f32 = 0.94;

pub(super) fn place(m: &mut Mesh, start: usize, origin: Vec3, frame: Mat3) {
    for vertex in &mut m.vtx[start..] {
        vertex.p = (origin + frame * Vec3::from(vertex.p)).into();
        vertex.n = (frame * Vec3::from(vertex.n)).into();
    }
}

pub(crate) fn fixtures(m: &mut Mesh, role: usize, counter: Vec3, face: Vec3, fine: bool) {
    let start = m.vtx.len();
    let mut a = Art { m, fine };
    match role {
        2 => anvil(&mut a),
        6 => oven(&mut a),
        _ => return,
    }
    let front = Y.cross(face);
    place(
        m,
        start,
        counter + front * 2.17,
        Mat3::from_cols(-face, Y, front),
    );
}

pub(super) fn block(a: &mut Art, p: Vec3, size: Vec3, color: Vec3, mat: f32) {
    let axes = Mat3::from_diagonal(size * 0.5);
    let (x, y, z) = (axes.x_axis, axes.y_axis, axes.z_axis);
    for (along, up, out) in [(x, y, z), (y, z, x), (z, x, y)] {
        for s in [-1., 1.] {
            let c = p + out * s;
            let u = along * s;
            a.face([c - u - up, c + u - up, c + u + up, c - u + up], color, mat);
        }
    }
}

fn anvil(a: &mut Art) {
    let p = vec3(0., ANVIL, 0.633);
    block(a, p - Y * 0.128, vec3(0.41, 0.034, 0.195), IRON, 106.);
    block(a, p - Y * 0.077, vec3(0.211, 0.083, 0.147), IRON, 106.);
    block(a, p - Y * 0.026, vec3(0.476, 0.052, 0.19), STEEL, 106.);
    a.lathe(
        p - Vec3::X * 0.218 - Y * 0.041,
        -Vec3::X,
        &[(0., 0.048), (0.062, 0.043), (0.215, 0.008)],
        if a.fine { 12 } else { 6 },
        STEEL,
        106.,
        true,
    );
}

fn oven(a: &mut Art) {
    let clay = vec3(0.55, 0.237, 0.122);
    let stone = vec3(0.37, 0.287, 0.223);
    let z = MOUTH + 0.331;
    // Cantilever the kneading board from the trough with two oak braces.
    a.board(
        vec3(0., BOARD - 0.028, 0.593),
        0.944,
        0.696,
        0.056,
        OAK * 1.43,
    );
    for side in [-1., 1.] {
        a.beam(
            vec3(side * 0.345, 0.651, 1.025),
            vec3(side * 0.345, BOARD - 0.066, 0.323),
            0.055,
            0.074,
            OAK,
        );
    }
    block(
        a,
        vec3(0., BOARD - 0.029, z),
        vec3(0.994, 0.058, 0.662),
        stone,
        105.,
    );
    block(
        a,
        vec3(0., BOARD + 0.232, z + 0.28),
        vec3(0.742, 0.464, 0.099),
        IRON,
        105.,
    );
    for side in [-1., 1.] {
        let p = vec3(side * 0.42, BOARD + 0.082, z);
        block(a, p, vec3(0.143, 0.164, 0.662), clay, 105.);
        a.rod(
            vec3(side * 0.31, BOARD + 0.018, z - 0.209),
            vec3(side * 0.31, BOARD + 0.018, z + 0.22),
            0.019,
            vec3(2.94, 0.63, 0.085),
            110.,
        );
    }
    let n = if a.fine { 13 } else { 7 };
    let centre = vec3(0., BOARD + 0.164, z);
    for i in 0..n {
        let step = PI / n as f32;
        let rot = Mat3::from_rotation_z((i as f32 + 0.5) * step);
        let start = a.m.vtx.len();
        let centreline = Vec3::X * 0.415;
        let length = 0.83 * (step * 0.5).tan();
        block(
            a,
            centreline,
            vec3(0.148, length, 0.662),
            clay * if i % 2 == 0 { 0.95 } else { 1.07 },
            105.,
        );
        if a.fine {
            block(
                a,
                centreline - Vec3::Z * 0.337,
                vec3(0.159, length * 0.97, 0.026),
                if i == n / 2 { stone * 1.57 } else { stone },
                105.,
            );
        }
        place(a.m, start, centre, rot);
    }
    a.rod(
        vec3(0.2, 1.49, z + 0.1),
        vec3(0.2, 1.82, z + 0.1),
        0.087,
        IRON,
        106.,
    );
    a.hoop(vec3(0.2, 1.808, z + 0.1), Y, 0.09, 0.013, STEEL, 106.);
}
