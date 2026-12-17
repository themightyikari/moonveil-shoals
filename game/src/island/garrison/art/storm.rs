// The bind pose is measured in units of model height. The rear end of the
// body sits well ahead of the imported tail's centre. Put the feet at origin.
fn wyrm(m: &mut Mesh, a: &Pose, lod: usize) {
    let index = (a.style - 8) as usize;
    let source = shape(index + 12, lod);
    let (pivot, hinge) = [(0.58, 0.51), (0.39, 0.52), (0.42, 0.54)][index];
    let length = 4.65;
    let dead = ramp((a.dead - 0.12) / 0.56);
    let jolt = impact(a);
    let flap = (a.age * 2.4 + a.gait * 0.11).sin() * (1. - dead);
    let contact = a.contact.clamp(0.24, 0.58);
    let strike = ramp(a.swing / contact) * (1. - ramp((a.swing - contact) / (1. - contact)));
    let charge = ramp(a.wind)
        + if a.swing > 0. {
            1. - ramp(a.swing * 2.7)
        } else {
            0.
        };
    let lunge = if a.attack == 1 { 0.2 } else { 1. };
    let base = ry(a.yaw) * rz(dead * 0.32 - jolt * 0.13 * a.impulse.x) * rx(-0.13 * jolt);
    let origin = a.p
        + Y * (0.02 + 0.085 * flap * flap)
        + ry(a.yaw) * a.impulse * (0.24 * jolt + 0.42 * dead);
    let tint = [
        vec3(0.21, 0.96, 2.45),
        vec3(0.22, 1.75, 0.64),
        vec3(2.4, 0.74, 0.09),
    ][index];
    let start = m.vtx.len() as u32;
    for v in &source.v {
        let mut p = v.p - Z * pivot;
        let side = p.x.signum();
        let x = p.x.abs();
        let tail = ramp((-p.z - 0.09) * 2.3) * ramp((0.49 - p.y) * 8.);
        let wing = ramp((x - 0.095) * 6.5) * ramp((p.y - 0.34) * 6.);
        let neck = ramp((p.y - 0.44) * 3.) * (1. - wing) * ramp((p.z + 0.18) * 7.);
        let leg = ramp((0.38 - p.y) * 4.8) * (1. - tail);
        let hinge_rot = rz(side
            * wing
            * (0.245 * flap + 0.35 * charge - 0.49 * strike + 0.41 * jolt - 0.87 * dead))
            * ry(side
                * wing
                * (0.25 * (a.age * 2.4 - x * 3.1).cos() * (1. - dead) - 0.24 + 0.69 * dead));
        let shoulder = vec3(side * 0.106, hinge, -0.04);
        p = shoulder + hinge_rot * (p - shoulder);
        let turn =
            ry(0.38 * tail * (a.age * 1.85 + 3.8 * p.z).sin() + 0.12 * neck * (a.age * 1.6).sin());
        let head = rx(neck
            * (0.16 - 0.29 * charge + 0.59 * strike * lunge + 0.05 * flap - 0.43 * jolt
                + 0.51 * a.stagger
                + 1.18 * dead));
        p = turn * (Y * hinge + head * (p - Y * hinge));
        p.z += leg * side * a.gait.sin() * a.speed.min(1.) * 0.102 + neck * 0.079 * strike;
        p.y += leg * (side * a.gait.cos()).max(0.) * 0.082 * a.speed.min(1.)
            + tail * 0.047 * (a.age * 2.9 + 5. * p.z).cos();
        let vein = wing * charge * 0.54 + neck * charge * 0.49;
        let mut world = origin + base * p * length;
        world.y -= dead * 1.1;
        world.y = world.y.max(a.p.y - 0.026) - 4.65 * ramp((a.dead - 0.78) / 0.22);
        m.v(
            world,
            base * turn * head * hinge_rot * v.n,
            v.c * 1.31 + tint * vein + vec3(1., 0.12, 0.02) * a.hurt,
            SKIN,
            1.,
        );
    }
    m.idx.extend(source.i.iter().map(|i| start + *i as u32));
    if a.attack == 1 && charge > 0.01 {
        let glow = origin + base * vec3(0., 2.72, 1.84);
        for j in 0..12 {
            let t = j as f32 * 2.4 + a.age * 6.;
            super::effects::gem(
                m,
                glow + base * vec3(t.cos(), t.sin(), 0.) * 0.29 * (1.1 - charge),
                base,
                Vec3::splat(0.035 + 0.079 * charge),
                tint,
                FIRE,
            );
        }
    }
}

pub(in crate::island) fn weapon(
    m: &mut Mesh,
    j: usize,
    origin: Vec3,
    axes: Mat3,
    size: f32,
    tint: Vec3,
) {
    let model = shape(22 + j, 0);
    let start = m.vtx.len() as u32;
    for v in &model.v {
        let rgb = (v.c * 1.65 + Vec3::splat(0.034)) * tint;
        m.v(origin + axes * v.p * size, axes * v.n, rgb, SKIN, 1.);
    }
    m.idx.extend(model.i.iter().map(|&i| start + i as u32))
}

fn fit_handle(j: usize, p: &mut Vec3, n: &mut Vec3) {
    // Centre the socket on the cross-section at the grip. The source
    // models are centred on the entire silhouette, including the head.
    let hand = [
        vec3(0., 0.33, -0.005),
        vec3(0.006, 0.33, -0.001),
        vec3(0.093, 0.5, 0.),
        vec3(0.015, 0.24, -0.001),
        vec3(0.070, 0.24, -0.003),
    ][j];
    *p -= hand;
    // Narrow the handle before the one-time winding validation. The
    // inverse transpose includes the slope at either end of the wrap.
    let size = [1.75, 1.46, 1.12, 0.98, 0.87][j];
    let t = ((p.y.abs() * size - 0.064) / 0.085).clamp(0., 1.);
    let radius = [0.78, 0.62, 0.76, 0.46, 0.53][j];
    let width = radius + ramp(t) * (1. - radius);
    let slope = (1. - radius) * 6. * t * (1. - t) * size * p.y.signum() / 0.085;
    n.y = n.y * width - slope * (p.x * n.x + p.z * n.z);
    *n = n.normalize_or(Y);
    p.x *= width;
    p.z *= width;
}
