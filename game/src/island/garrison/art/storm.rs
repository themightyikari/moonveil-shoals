// The imported tails shift the centre of each bind pose. Use the hips as
// the origin and classify vertices once per LOD, including the jaw hinge.
const WYRM_HIP: [f32; 3] = [0.58, 0.39, 0.42];
const WYRM_MOUTH: [Vec3; 3] = [
    Vec3::new(0., 0.69, 0.258),
    Vec3::new(0., 0.638, 0.35),
    Vec3::new(0., 0.682, 0.348),
];

fn wyrm_skin(index: usize, p: Vec3) -> (usize, usize, f32) {
    let i = usize::from(p.x > 0.);
    let x = p.x.abs();
    let jaw = WYRM_MOUTH[index];
    if p.y > 0.36 && x > 0.091 {
        let arm = 3 + i;
        if x > 0.32 {
            return (arm, arm + 2, ramp((x - 0.32) * 4.3));
        }
        return (0, arm, ramp((x - 0.091) * 7.) * ramp((p.y - 0.36) * 6.));
    }
    if p.y > 0.37 {
        if p.y > jaw.y - 0.07 && p.z > jaw.z - 0.121 {
            return (
                2,
                14,
                ramp((jaw.y + 0.013 - p.y) * 29.) * ramp((p.z - jaw.z + 0.121) * 14.),
            );
        }
        if p.y > 0.535 {
            return (1, 2, ramp((p.y - 0.535) * 9.));
        }
        return (0, 1, ramp((p.y - 0.37) * 6.1));
    }
    let tail = -p.z;
    if tail > 0.22 || tail > 0.085 && x < 0.089 {
        if tail > 0.86 {
            return (8, 9, ramp((tail - 0.86) * 2.5));
        }
        if tail > 0.44 {
            return (7, 8, ramp((tail - 0.44) * 2.4));
        }
        return (0, 7, ramp((tail - 0.085) * 2.85));
    }
    let fore = p.z > [0.057, 0.083, 0.062][index];
    let leg = (if fore { 10 } else { 12 }) + i;
    (0, leg, ramp((0.344 - p.y) * 4.4))
}

fn wyrm_rig(a: &Pose, index: usize) -> Rig {
    let mut rig = Rig::timed(a);
    let (w, c, f) = (rig.prepare, rig.cast, rig.finish);
    let contact = (c - f).max(0.);
    let dead = ramp((a.dead - 0.105) / 0.52);
    let alive = 1. - dead;
    let hit = impact(a);
    let stride = a.gait.sin() * rig.run;
    let sweep = a.attack == 0;
    let breath = a.attack == 1;
    let stomp = a.attack == 2;
    let turn = if sweep {
        -0.47 * w + 0.28 * c + 0.19 * f
    } else {
        0.
    };
    let heave = if stomp {
        0.078 * w - 0.082 * contact
    } else {
        -0.023 * w
    };
    let pulse = (a.age * 2.14).sin() * alive;
    let trunk = Joint::ID
        .slide(
            Y * (heave + 0.009 * pulse
                - 0.018 * stride * stride
                - 0.061 * a.stagger
                - 0.164 * dead)
                + Z * (0.042 * contact - 0.029 * w)
                + X * 0.019 * stride,
        )
        .bend(
            Y * 0.26,
            ry(turn)
                * rz(0.035 * stride - 0.135 * hit * a.impulse.x + dead * 0.32)
                * rx(-heave * 1.98 - 0.115 * hit + 0.16 * dead),
        );
    rig.joint[0] = trunk;
    let nod = if breath {
        -0.31 * w + 0.36 * c
    } else {
        -0.18 * w + 0.29 * c
    };
    let neck = trunk.bend(
        Y * 0.409,
        ry(0.099 * (a.age * 1.31).sin() * alive - turn * 0.52)
            * rx(0.071 + nod - 0.31 * hit + 0.24 * a.stagger + dead * 0.99),
    );
    let chin = WYRM_MOUTH[index] - Z * 0.121;
    let head = neck.bend(chin, rx(0.12 + 0.046 * pulse + 0.17 * f - 0.19 * nod));
    let gape = if breath {
        0.41 * w + 0.57 * contact
    } else {
        0.24 * w + 0.11 * c
    };
    rig.joint[1] = neck;
    rig.joint[2] = head;
    rig.joint[14] = head.bend(chin, rx(gape + 0.075 * hit + 0.03 * pulse));

    for i in 0..2 {
        let side = i as f32 * 2. - 1.;
        let hinge = vec3(side * 0.106, [0.51, 0.52, 0.54][index], -0.04);
        let lead = if sweep { 1. + 0.49 * side } else { 0.55 };
        let flap = (a.age * 2.41).sin() * alive;
        let reach = lead * (-0.37 * w + 0.77 * c - 0.39 * f);
        let wing = trunk.bend(
            hinge,
            ry(side * (-0.24 - reach + 0.77 * dead))
                * rz(side * (0.174 * flap + 0.25 * w - 0.39 * contact + 0.23 * hit - 0.58 * dead)),
        );
        rig.joint[3 + i] = wing;
        rig.joint[5 + i] = wing.bend(
            hinge + vec3(side * 0.245, 0.166, 0.),
            rz(side * (0.198 * (a.age * 2.41 - 0.89).sin() * alive - 0.31 * f - 0.52 * dead))
                * ry(side * (0.31 * w - 0.36 * contact + 0.38 * dead)),
        );

        for pair in 0..2 {
            let fore = pair == 0;
            let phase = PI * ((pair + i) % 2) as f32 + if fore { 0. } else { 0.86 };
            let z = if fore {
                [0.156, 0.263, 0.245]
            } else {
                [0.012, -0.035, -0.098]
            };
            let ankle = vec3(side * [0.137, 0.204, 0.224][index], 0.065, z[index]);
            let mut step = a.foot(ankle, phase, 0.63, 0.059);
            if stomp && fore {
                step += vec3(0.023 * side, 0.157, 0.043) * w;
            }
            step.y += a.ground_at(ankle + step);
            let leg = Joint::ID.bend(ankle, rx(-step.y * 1.4)).slide(step);
            rig.joint[10 + 2 * pair + i] = leg.bend(ankle + Y * 0.147, rz(-side * 0.72 * dead));
        }
    }
    let mut tail = trunk;
    for i in 0..3 {
        let wave = 0.24 * (a.age * 1.83 - 1.1 * i as f32).sin() * alive;
        tail = tail.bend(
            vec3(0., 0.21, [-0.118, -0.49, -0.94][i]),
            ry(wave - 0.48 * turn + 0.17 * hit + 0.24 * dead)
                * rx(0.052 * pulse + 0.15 * w - 0.09 * contact),
        );
        rig.joint[7 + i] = tail;
    }
    rig
}

fn wyrm(m: &mut Mesh, a: &Pose, lod: usize) {
    let index = (a.style - 8) as usize;
    let source = shape(index + 12, lod);
    let rig = wyrm_rig(a, index);
    let length = a.height();
    let vanish = ramp((a.dead - 0.78) / 0.22);
    let dead = ramp((a.dead - 0.12) / 0.56);
    let base = ry(a.yaw);
    let origin = a.p + base * a.impulse * (0.42 * dead);
    let tint = [
        vec3(0.21, 0.96, 2.45),
        vec3(0.22, 1.75, 0.64),
        vec3(2.4, 0.74, 0.09),
    ][index];
    let start = m.vtx.len() as u32;
    m.vtx.reserve(source.v.len());
    m.idx.reserve(source.i.len());
    for v in &source.v {
        let (l, r) = (rig.joint[v.a], rig.joint[v.b]);
        let mut p = l.at(v.p).lerp(r.at(v.p), v.w);
        let n = (l.r * v.n).lerp(r.r * v.n, v.w).normalize_or(v.n);
        let vein = ramp((v.p.y - 0.34) * 6.) * rig.glow * 0.54;
        let floor = if a.ground.is_some() && (10..=13).contains(&v.b) {
            -0.11
        } else {
            0.
        };
        p.y = p.y.max(floor) - vanish;
        m.v(
            origin + base * p * length,
            base * n,
            (v.c * 1.31 + tint * vein + vec3(1., 0.12, 0.02) * a.hurt) * (1. - vanish),
            SKIN,
            1.,
        );
    }
    m.idx.extend(source.i.iter().map(|i| start + *i as u32));
    if a.attack == 1 && rig.prepare > 0.01 {
        let glow = origin + base * rig.joint[2].at(WYRM_MOUTH[index]) * length;
        for j in 0..12 {
            let t = j as f32 * 2.4 + a.age * 6.;
            super::effects::gem(
                m,
                glow + base * vec3(t.cos(), t.sin(), 0.) * 0.29 * (1.1 - rig.prepare),
                base,
                Vec3::splat(0.035 + 0.079 * rig.prepare),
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
