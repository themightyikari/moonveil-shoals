//! A partially buried baleen whale. The mandibles have fallen away from a
//! long, tapered rostrum. Distal vertebrae lie in the silt below the ribs.
use super::*;

// Broken shells and streaks of bacteria settle in the lee of the carcass.
// Small lenticular shells have paired valves, and tilt toward the current.
fn mussels(m: &mut Mesh, p: Vec3, r: f32, g: &mut Rng) {
    let fossil = vec3(0.346, 0.442, 0.421);
    let nacre = vec3(0.546, 0.856, 0.794);
    for k in 0..21 {
        let a = 2.4 * k as f32;
        let q = anchored(p + radial(a) * (k as f32).sqrt() * r * 0.88);
        let dir = radial(a + g.sym());
        let v = UP.cross(dir);
        let sz = r * g.range(0.39, 1.23);
        let slope = (dir * 0.6 + UP * g.range(0.36, 1.13)).normalize();
        let tint = fossil.lerp(vec3(0.188, 0.146, 0.279), g.f32());
        for side in [-1., 1.] {
            let center = q + sz * (slope * 0.38 + v * side * 0.12);
            let axis = (slope + v * side * 0.113).normalize();
            ellipsoid(
                m,
                center,
                axis,
                vec3(0.173, 0.267, 0.744) * sz,
                tint,
                0.089,
                0.16,
                10,
            );
            bone(
                m,
                |t| {
                    center
                        + sz * (axis * (0.64 * t)
                            + UP.cross(axis).normalize() * side * (0.184 - 0.107 * t))
                },
                |_| 0.036 * sz,
                nacre,
            );
        }
    }
}
fn bone(m: &mut Mesh, path: impl Fn(f32) -> Vec3, r: impl Fn(f32) -> f32, color: Vec3) {
    sweep(m, 10, 14, 0., |t| {
        let p = path(t);
        let band = (p.z * 2.9 + p.y * 4. + p.x * 2.5).sin();
        let growth = (0.59 * band + 0.41 * (p.x * 11. + p.z * 6.).cos()).max(0.);
        (
            p,
            r(t),
            color.lerp(vec3(0.34, 0.51, 0.39), growth * 0.67),
            0.205 + 0.06 * band,
        )
    });
}

// Crimson worms colonise a small number of exposed joints. Branches thin
// to filaments at the end of their flexible feeding plumes.
fn scavengers(m: &mut Mesh, p: Vec3, r: f32, g: &mut Rng) {
    for k in 0..11 {
        let a = 2.4 * k as f32;
        let root = p + radial(a) * r * g.range(0.18, 1.) - UP * r * 0.16;
        let h = g.range(0.82, 2.11) * r;
        let hue = vec3(1., 0.22, 0.34).lerp(vec3(1., 0.51, 0.18), g.f32());
        sweep(m, 5, 6, h * 0.34, |t| {
            let dr = radial(a + 0.24 * (t * 5.).cos()) * (r * 0.44);
            let q = root + h * UP * t + dr * t * t;
            let fan = ramp(0.42, 0.8, t);
            (
                q,
                0.079 * r * (1. + 1.4 * fan) * (1. - 0.85 * ramp(0.83, 1., t)),
                vec3(0.72, 0.56, 0.44).lerp(hue, fan),
                0.14 + 0.55 * fan,
            )
        });
    }
}
// Long, flexible rays trace the actual seabed, even when one of the
// scavenging brittle stars straddles a change in sediment slope.
fn scavenger_star(m: &mut Mesh, spot: Vec3, r: f32, g: &mut Rng) {
    let p = anchored(spot) + UP * 0.052 * r;
    let light = vec3(1.061, 0.763, 0.592);
    let dark = vec3(0.974, 0.23, 0.114).lerp(vec3(0.86, 0.163, 0.502), g.f32());
    let phase = TAU * g.f32();
    ellipsoid(
        m,
        p,
        radial(phase),
        vec3(0.29, 0.148, 0.29) * r,
        dark,
        0.13,
        0.31,
        16,
    );
    for k in 0..5 {
        let a = phase + TAU * k as f32 / 5.;
        let dir = radial(a);
        let axis = UP.cross(dir);
        let length = g.range(0.88, 1.23);
        sweep(m, 6, 20, r * 0.085, |t| {
            let foot = p + r * (dir * (0.16 + length * t) + axis * 0.28 * t * (7. * t + a).sin());
            let q = anchored(foot) + UP * r * (0.09 - 0.068 * t);
            let ring = ((TAU * 5. * t).cos() * 0.5 + 0.5).powi(2);
            (
                q,
                r * (0.093 - 0.075 * t) * (1. + ring * 0.24),
                dark.lerp(light, ring * 0.76),
                0.21 + 0.25 * ring,
            )
        });
    }
}
pub(super) fn place(m: &mut Mesh, f: &Field) {
    let start = m.vtx.len();
    let mut g = Rng::new(f.key ^ 0xe84f);
    let yaw = g.range(-0.25, 0.36);
    let back = f.along * yaw.cos() + f.side() * yaw.sin();
    let side = UP.cross(back);
    let size = g.range(0.85, 1.18);
    let curl = g.sym();
    let ivory = vec3(0.934, 0.849, 0.664);
    let cream = vec3(1., 0.944, 0.786);
    let chalk = ivory.lerp(vec3(0.49, 0.818, 0.697), g.range(0., 0.24));
    let station = |z: f32| f.fall + size * (back * z + side * (z * z * 0.023 * curl));
    let point = |z: f32| {
        let height = 0.068 + 1.78 * ramp(-4.8, -1.6, z) * ramp(4.21, 0.28, z);
        anchored(station(z)) + UP * height * size
    };
    let base = point(-2.72);
    let shape = |p| base + size * p;
    let head = shape(-0.19 * back - UP * 0.47);
    ellipsoid(
        m,
        head,
        back,
        vec3(1.07, 0.78, 0.84) * size,
        chalk,
        0.11,
        0.19,
        28,
    );
    m.block(head, 1.06 * size);
    let root = anchored(station(-6.87)) + UP * 0.147 * size;
    // The fused neck connects the heavier temporal bones to the first
    // thoracic centrum. Rows of overlapping plates frame the nasal trough.
    let nape = point(-2.08);
    bone(
        m,
        |t| head.lerp(nape, t),
        |t| size * (0.55 - 0.32 * t),
        chalk,
    );
    let nose = head - 0.218 * size * back;
    let palate = |u: f32| nose.lerp(root, u) + size * UP * (0.231 * (u * PI).sin() - 0.067);
    for j in 0..15 {
        let t = j as f32 / 16.;
        let width = (0.942 - 0.89 * t.powf(0.76)) * size;
        ellipsoid(
            m,
            palate(t),
            back,
            vec3(width, 0.225 * width + 0.057, 0.249 * size),
            chalk.lerp(cream, 0.41 * t),
            0.107,
            0.18,
            16,
        );
    }
    // Slender paired premaxillae with an exposed nasal channel.
    for sign in [-1., 1.] {
        let flank = side * sign;
        let orbit = head + size * (1.02 * flank - 0.21 * UP + 0.08 * back);
        let crest = head + size * (0.625 * UP + 0.222 * back);
        bone(
            m,
            |t| crest.lerp(orbit, t) + size * (0.16 * UP + 0.1 * flank) * (PI * t).sin(),
            |t| size * (0.104 + 0.127 * (1. - t)),
            cream,
        );
        let collar = head + size * (0.36 * back + 0.56 * flank);
        ellipsoid(
            m,
            collar,
            back,
            vec3(0.416, 0.575, 0.524) * size,
            ivory,
            0.19,
            0.18,
            22,
        );
        ellipsoid(
            m,
            orbit,
            back,
            vec3(0.24, 0.18, 0.32) * size,
            vec3(0.14, 0.195, 0.171),
            0.21,
            0.06,
            16,
        );
        let loop_at =
            |u: f32| orbit + size * (flank * 0.04 + UP * 0.27 * u.sin() + back * 0.42 * u.cos());
        bone(
            m,
            |t| loop_at(t * PI),
            |t| size * (0.10 + 0.064 * (t * PI).sin()),
            cream,
        );
        bone(m, |t| loop_at(-t * PI), |_| size * 0.08, chalk);
        let high = head + size * (0.43 * flank + 0.41 * UP);
        bone(
            m,
            |t| {
                high.lerp(root, t)
                    + size * (0.22 * UP - 0.21 * flank) * (t * PI).sin()
                    + size * flank * t * 0.067
            },
            |t| size * (0.049 + 0.25 * (1. - t).powf(1.32)),
            cream,
        );
        bone(
            m,
            |t| orbit.lerp(root, t) + size * (UP * 0.22 + flank * 0.079) * (t * PI).sin(),
            |t| size * (0.26 - 0.21 * t),
            chalk,
        );
        let jaw = anchored(station(-2.53) + flank * 1.21 * size) + UP * 0.142 * size;
        let tip = anchored(root + size * (flank * 0.22 - back * 0.42)) + UP * 0.064 * size;
        bone(
            m,
            |t| {
                anchored(jaw.lerp(tip, t) + size * flank * 0.61 * (t * PI).sin())
                    + UP * size * (0.142 - 0.078 * t)
            },
            |t| size * (0.098 + 0.16 * (1. - t).powi(4)),
            ivory,
        );
        let hole = head + size * (0.29 * flank + 0.695 * UP - 0.08 * back);
        ellipsoid(
            m,
            hole,
            back,
            vec3(0.112, 0.073, 0.194) * size,
            vec3(0.15, 0.113, 0.14),
            0.042,
            0.08,
            14,
        );
        // Fallen scapula with raised central ridge and a disarticulated flipper.
        let shoulder = anchored(station(-1.59) + flank * size * 2.36) + UP * size * 0.084;
        let out = (flank + 0.36 * back).normalize();
        ellipsoid(
            m,
            shoulder,
            out,
            vec3(0.57, 0.16, 0.89) * size,
            chalk,
            0.31,
            0.23,
            22,
        );
        bone(
            m,
            |t| shoulder + size * (out * (1.44 * t - 0.6) + UP * 0.154),
            |t| size * (0.02 + 0.094 * t),
            cream,
        );
        for j in 0..2 {
            let u = anchored(shoulder + size * (out * 0.83 + back * j as f32 * 0.28))
                + UP * size * 0.076;
            let v = anchored(u + size * out * 0.87) + UP * size * 0.078;
            bone(
                m,
                |t| u.lerp(v, t),
                |t| size * (0.09 + 0.073 * (t * PI).cos().powi(4)),
                ivory,
            );
        }
        let wrist = anchored(shoulder + size * (out * 1.85 + back * 0.14)) + UP * size * 0.07;
        ellipsoid(
            m,
            wrist,
            out,
            vec3(0.37, 0.121, 0.21) * size,
            chalk,
            0.22,
            0.151,
            14,
        );
        let mut jitter = Rng::new(f.key ^ if sign > 0. { 0x43991 } else { 0x12482 });
        for finger in -2i32..=2 {
            let n = finger as f32;
            let mut from = wrist + size * (0.144 * n * back + 0.188 * out);
            let count = 5 - finger.unsigned_abs();
            for joint in 0..count {
                let len = size * (0.295 - 0.022 * joint as f32);
                let dir = (out + back * (0.116 * n + jitter.sym() * 0.094)).normalize();
                let to = anchored(from + len * dir) + UP * 0.039 * size;
                if jitter.chance(0.92) {
                    let joint_radius = (0.065 - 0.006 * joint as f32) * size;
                    bone(
                        m,
                        |t| from.lerp(to, t * 0.96),
                        |t| joint_radius * (1. - 0.31 * (PI * t).sin()),
                        chalk,
                    );
                }
                from = to;
            }
        }
        scavengers(m, shoulder + UP * 0.153 * size, 0.14 * size, &mut g);
        scavengers(m, collar + UP * 0.43 * size, 0.16 * size, &mut jitter);
        for index in 0..5 {
            let pos = if index == 0 {
                tip
            } else {
                station(jitter.range(-4.1, 4.4)) + flank * jitter.range(1.72, 3.8) * size
            };
            let s = size * jitter.range(0.18, 0.43);
            scavenger_star(m, pos, s, &mut jitter);
        }
    }
    // Successive flattened centra. Paired transverse processes shorten along
    // the tail while the neural spines diminish into the mud.
    let mut pos = -2.08;
    let mut reef = Rng::new(f.key ^ 0x0772a);
    let mut rib_stations = Vec::new();
    let mut last_joint: Option<Vec3> = None;
    // A narrow ochre ligament remains between raised centra. Beyond the
    // last attached rib the displaced discs settle separately in the mud.
    for j in 0..36 {
        let p = point(pos);
        let scale = 1. - 0.61 * ramp(1.5, 8.4, pos);
        let radius = (0.234 + 0.02 * g.sym()) * size * scale;
        let direction = (station(pos + 0.15) - station(pos - 0.15)).normalize();
        if (1..=12).contains(&j) {
            rib_stations.push((pos, p));
        }
        if pos < 4.53 {
            if let Some(last) = last_joint {
                bone(
                    m,
                    |t| p.lerp(last, t),
                    |t| radius * (0.72 + 0.26 * (t * PI).cos().powi(2)),
                    ivory.lerp(vec3(0.49, 0.314, 0.198), 0.66),
                );
            }
            last_joint = Some(p);
        }
        let flank = UP.cross(direction);
        let next = g.range(0.38, 0.447) * scale;
        if j < 19 || g.chance(0.87) {
            ellipsoid(
                m,
                p,
                direction,
                vec3(radius, 1.05 * radius, 0.475 * size * next),
                chalk,
                0.093,
                0.21,
                14,
            );
            m.block(p, 1.15 * radius);
            let blade = (0.38 + g.range(0.05, 0.43)) * (1. - 0.47 * ramp(1., 5., pos));
            bone(
                m,
                |t| p + size * scale * (UP * blade * t + direction * (0.16 * t * t + 0.11 * t)),
                |t| radius * (0.61 - 0.38 * t),
                ivory,
            );
            for sign in [-1., 1.] {
                let elbow = p + flank * radius * sign * 2.28;
                bone(
                    m,
                    |t| p.lerp(elbow, t) + UP * radius * t * (1. - t),
                    |t| radius * (0.47 - 0.22 * t),
                    cream,
                );
            }
            if g.chance(0.23) {
                scavengers(m, p + UP * radius * 0.86, radius * 0.54, &mut g);
            }
        }
        pos += next;
    }
    // Rib curvature is highest near the spine. Broken tips reveal the interior.
    for (i, (z, p)) in rib_stations.into_iter().enumerate() {
        let girth = 0.88 + 0.16 * (z * 0.86).cos() - 0.052 * z;
        for sign in [-1., 1.] {
            let flank = side * sign;
            let end = if g.chance(0.17) {
                g.range(0.28, 0.76)
            } else {
                1.
            };
            let reach = size * girth * g.range(0.96, 1.026);
            let lift = g.range(0.04, 0.13);
            let slant = 0.31 + 0.102 * z + reef.range(-0.11, 0.11);
            let curl = reef.range(1.91, 2.34);
            let q =
                anchored(p + back * (size * slant) + flank * reach * (1.63 * curl.sin() + 0.03))
                    - UP * size * 0.031;
            let shape = |u: f32| {
                let t = u * end;
                let angle = t * curl;
                let span = (angle.sin() * 1.63 + 0.03 * t * t) * reach;
                let sag = lerp(p.y, q.y, t * t);
                (p + flank * span + back * (slant * size * t * t)).with_y(
                    sag + reach * (lift + 0.32 * (t * PI).sin() - 0.10 * t - 0.074 * t.powi(6)),
                )
            };
            bone(
                m,
                shape,
                |t| size * (0.065 + 0.05 * (1. - t) + 0.047 * (t * PI).cos().powi(8)),
                if i % 3 == 0 { chalk } else { cream },
            );
            for k in 0..9 {
                m.block(shape((k as f32 + 0.5) / 9.), size * 0.163);
            }
            if end > 0.98 && reef.chance(0.32) {
                let s = size * reef.range(0.076, 0.134);
                mussels(m, q + flank * 0.17 * size, s, &mut reef);
            }
            if g.chance(0.3) {
                scavengers(m, shape(0.38) + UP * size * 0.063, 0.106 * size, &mut g)
            }
        }
    }
    // Manganese collects in pits. A tide mark follows the buried bone and
    // pale sulphide bloom follows cracks through the older joint surfaces.
    let floor = anchored(f.fall).y;
    let salt = f.key as u32;
    for v in &mut m.vtx[start..] {
        let c = Vec3::from(v.col);
        if c.y < 0.49 || c.x < 0.46 || v.motion[0] > 0. {
            continue;
        }
        let p = Vec3::from(v.p);
        let u = p.x + 0.421 * p.y;
        let w = p.z + 0.637 * p.y;
        let block = vnoise2(1.73 * u, 1.73 * w, salt);
        let fleck = vnoise2(12.3 * u, 12.3 * w, salt ^ 0x9deb);
        let patch = ramp(0.51, 0.79, 0.59 * block + 0.41 * fleck);
        let low = ramp(0.61, 0.03, p.y - floor);
        let tint = c
            .lerp(vec3(0.452, 0.323, 0.246), patch * 0.58)
            .lerp(vec3(0.287, 0.386, 0.299), low * 0.51);
        let rim = ramp(0.31, 0.38, block) * ramp(0.445, 0.38, block) * fleck;
        v.col = tint.lerp(vec3(0.489, 0.953, 0.847), rim * 0.69).into();
        v.motion[3] += rim * 0.34;
    }
}
