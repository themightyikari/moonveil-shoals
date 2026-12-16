//! Remains of a square rig, hung askew on its starboard lift.
//! The torn cloth is generated as a sheet. Keep only fabric connected
//! to the head rope so a torn-out piece cannot hover in the current.
use super::*;
use glam::vec3;
type Paint = [f32; 3];
const OAK: f32 = 0.;
const SAIL: f32 = 1.;
const BRASS: f32 = 2.;
const HEMP: f32 = 3.;

fn rod(mb: &mut Mb, a: Vec3, b: Vec3, r: f32, taper: f32, c: Paint, kind: f32) {
    let sides = if r > 0.06 {
        16
    } else if r > 0.023 {
        10
    } else {
        6
    };
    tube(
        mb,
        &[a, b],
        &[r, r * taper],
        sides,
        &|v| mul3(c, 0.77 + 0.23 * v),
        8.,
        &|_| [0., kind, 0., 0.],
        true,
    );
}

// Rusted hoop and green patina on the lip.
fn hoop(mb: &mut Mb, p: Vec3, axis: Vec3, r: f32, width: f32) {
    let mut line = Vec::new();
    let (e, f) = axis.normalize().any_orthonormal_pair();
    for j in 0..=22 {
        let t = TAU * j as f32 / 22.;
        line.push(p + r * (e * t.cos() + f * t.sin()));
    }
    tube(
        mb,
        &line,
        &[width; 23],
        7,
        &|t| mix3(hex(0x35736f), hex(0xe4a250), 0.47 + 0.35 * (t * TAU).cos()),
        8.,
        &|_| [0., BRASS, 0., 0.],
        false,
    );
}

// Coils round the spars, wound continuously in three dimensions.
fn bind(mb: &mut Mb, p: Vec3, axis: Vec3, r: f32, n: usize) {
    let axis = axis.normalize();
    let (e, f) = axis.any_orthonormal_pair();
    let step = (r * 0.27).clamp(0.011, 0.029);
    let line: Vec<_> = (0..=n * 14)
        .map(|i| {
            let t = i as f32 / 14.;
            p + axis * (step * (t - 0.5 * n as f32))
                + r * (e * (t * TAU).cos() + f * (t * TAU).sin())
        })
        .collect();
    tube(
        mb,
        &line,
        &vec![step * 0.56; line.len()],
        6,
        &|t| mix3(hex(0x54423a), hex(0xb39765), 0.53 + 0.41 * (t * 44.).sin()),
        8.,
        &|_| [0., HEMP, 0., 0.],
        true,
    );
}

fn sag(a: Vec3, b: Vec3, bow: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t) + bow * (4. * t * (1. - t))
}

fn line(mb: &mut Mb, a: Vec3, b: Vec3, bow: Vec3, r: f32) {
    let n = if a.distance(b) > 3. { 20 } else { 11 };
    let path: Vec<_> = (0..=n)
        .map(|i| sag(a, b, bow, i as f32 / n as f32))
        .collect();
    tube(
        mb,
        &path,
        &vec![r; n + 1],
        6,
        &|t| mix3(hex(0x302524), hex(0x886961), 0.4 + 0.25 * (17. * t).sin()),
        8.,
        &|_| [0., HEMP, 0., 0.],
        false,
    );
}

// Jagged longitudinal splinters still clinging to the sheared heartwood.
fn fracture(mb: &mut Mb, at: Vec3, d: Vec3, r: f32, len: f32, rng: &mut Rng) {
    let d = d.normalize();
    let (e, f) = d.any_orthonormal_pair();
    for i in 0..18 {
        let t = TAU * (i as f32 * 0.618034);
        let out = e * t.cos() + f * t.sin();
        let p = at + out * r * rng.range(0.38, 0.87);
        let b = p + out * rng.range(0.08, 0.52) * r;
        let q = b + d * rng.range(0.21, 1.) * len + out * r * 0.4;
        tube(
            mb,
            &[p - d * r, b, q],
            &[r * 0.286, r * 0.187, r * 0.024],
            5,
            &|v| mix3(hex(0x4b3528), hex(0xd8a967), v),
            8.,
            &|_| [0., OAK, 0., 0.],
            true,
        );
    }
}

fn mast(t: f32) -> Vec3 {
    vec3(-1.1, 0.37, 0.).lerp(vec3(-2.068, 6.08, -0.58), t)
}
fn yard(u: f32) -> Vec3 {
    mast(0.787) + vec3(0., 0., 0.169) + vec3(6.11, -1.65, 1.97) * (u - 0.51)
        - Vec3::Y * (0.103 * (u * PI).sin())
}

// Folds build gradually off the head rope. The longest shreds spill
// down-current, with loose wefts curled around the open foot.
fn fabric(u: f32, v: f32) -> Vec3 {
    let drift = 0.14 * (u * 22. + v * 3.7).sin() + 0.067 * (u * 59. - v * 4.2).cos();
    let roll = u * TAU * 9.7 + v * 4.3 + drift * 3.;
    let pleat =
        0.113 * roll.sin() + 0.038 * (roll * 2.3 + v * 4.).cos() + 0.016 * (roll * 4.3).sin();
    let fold = 0.11 * roll.cos() + 0.019 * (roll * 2.3 + v * 4.).sin();
    let loose = 1. - (-v * 11.).exp();
    yard(u)
        + vec3(
            v * (0.62 + 0.55 * v + drift) + loose * 0.27 * fold,
            -0.062 - v * (2.71 + 0.11 * (9. * u).sin()) + loose * drift * 0.47,
            0.066 + 0.55 * (2.7 * v).sin() + 0.27 * v * (u * 15. + v * 4.).sin() + loose * pleat,
        )
}

fn cloth_color(u: f32, v: f32) -> Paint {
    let mottling = fbm2(7. * u, 6. * v, 5, 307);
    let grain = vnoise2(61. * u, 23. * v, 331);
    let accretion = mottling * 0.68 + grain * 0.32;
    let age = smoothstep(0.423, 0.805, accretion + v * 0.23);
    let dye = hex(0x155667);
    let mut cloth = mix3(hex(0xe8cf9d), hex(0x406f65), age);
    // Folded hems, old stitching and a worn band along the head rope.
    let edge = u.min(1. - u);
    let border = if (0.044..0.089).contains(&v) || edge < 0.017 {
        0.89
    } else if (0.102..0.115).contains(&v) || (0.022..0.028).contains(&edge) {
        0.69
    } else {
        0.
    };
    cloth = mix3(cloth, dye, border);
    // A salt-bleached crescent and one navigation star in the last
    // intact panel. Both follow the folds rather than facing the viewer.
    let x = (u - 0.382) * 6.16;
    let y = (v - 0.382) * 2.66;
    let r = x.hypot(y);
    let halo = (1. - smoothstep(0.006, 0.033, (r - 0.618).abs())) * 0.87;
    let moon =
        (1. - smoothstep(0.495, 0.523, r)) * smoothstep(0.416, 0.45, (x - 0.182).hypot(y + 0.093));
    let star = 1.
        - smoothstep(
            0.344,
            0.485,
            (x - 0.222).abs().sqrt() + 0.84 * (y + 0.096).abs().sqrt(),
        );
    let ink =
        saturate(moon.max(halo).max(star) * 1.15) * (1. - 0.74 * smoothstep(0.43, 0.87, accretion));
    cloth = mix3(cloth, dye, ink);
    let hem = (1. - smoothstep(0.013, 0.058, (u * 13.).fract().min(1. - (u * 13.).fract()))) * 0.31;
    mul3(
        cloth,
        (1. - hem) * (0.63 + 0.36 * grain + 0.25 * mottling) * (1. - 0.26 * v),
    )
}

fn intact(u: f32, v: f32) -> bool {
    if v < 0.038 {
        return true;
    }
    let stress = (fbm2(24. * u, 13. * v, 4, 115) - 0.5) * 0.132;
    let mut foot = 0.763
        + 0.143 * (u * 22.).sin()
        + 0.077 * (u * 53.).cos()
        + 0.082 * (u * 184.).sin()
        + stress;
    // Vary length by panel, letting several gashes run all the way out.
    for (at, w, amt) in [
        (0.041, 0.028, 0.4),
        (0.192, 0.026, 0.37),
        (0.263, 0.012, 0.18),
        (0.52, 0.014, 0.32),
        (0.621, 0.041, 0.57),
        (0.773, 0.016, 0.49),
        (0.884, 0.065, 0.61),
        (0.952, 0.008, 0.37),
    ] {
        let d = (u - at + stress * 0.185 + v * 0.008).abs() / w;
        foot -= amt * (1. - smoothstep(0., 1., d));
    }
    if v > foot {
        return false;
    }
    for (x, y, w, h) in [
        (0.102, 0.351, 0.026, 0.106),
        (0.229, 0.21, 0.012, 0.082),
        (0.522, 0.296, 0.023, 0.155),
        (0.554, 0.27, 0.009, 0.042),
        (0.727, 0.349, 0.04, 0.152),
        (0.67, 0.483, 0.009, 0.087),
        (0.331, 0.647, 0.014, 0.036),
        (0.902, 0.26, 0.016, 0.056),
    ] {
        let d = ((u - x + stress * 0.146 + (v - y) * 0.049) / w).hypot((v - y) / h);
        if d < 1. + stress * 6.9 {
            return false;
        }
    }
    true
}

fn canvas(mb: &mut Mb) {
    const W: usize = 316;
    const H: usize = 124;
    let mut cells = vec![0u8; W * H];
    let mut queue = Vec::new();
    for y in 0..H {
        for x in 0..W {
            let i = y * W + x;
            if y == 0 {
                cells[i] = 2;
                queue.push(i);
            } else if intact((x as f32 + 0.5) / W as f32, (y as f32 + 0.5) / H as f32) {
                cells[i] = 1;
            }
        }
    }
    while let Some(i) = queue.pop() {
        for j in [
            i.checked_sub(W),
            i.checked_sub(1).filter(|_| i % W != 0),
            Some(i + W).filter(|&j| j < cells.len()),
            Some(i + 1).filter(|&j| j % W != 0),
        ] {
            if let Some(j) = j {
                if cells[j] == 1 {
                    cells[j] = 2;
                    queue.push(j);
                }
            }
        }
    }
    let mut ids = vec![u32::MAX; (W + 1) * (H + 1)];
    for y in 0..H {
        for x in 0..W {
            if cells[y * W + x] != 2 {
                continue;
            }
            let mut corners = [0u32; 4];
            for (index, (i, j)) in [(x, y), (x, y + 1), (x + 1, y + 1), (x + 1, y)]
                .into_iter()
                .enumerate()
            {
                let id = &mut ids[j * (W + 1) + i];
                if *id == u32::MAX {
                    let u = i as f32 / W as f32;
                    let v = j as f32 / H as f32;
                    let du = fabric(u + 0.0008, v) - fabric(u - 0.0008, v);
                    let dv = fabric(u, v + 0.002) - fabric(u, v - 0.002);
                    let n = dv.cross(du).try_normalize().unwrap_or(Vec3::Z);
                    *id = mb.v(
                        fabric(u, v),
                        n,
                        cloth_color(u, v),
                        8.,
                        [0.94 * v, SAIL, u, 0.],
                    );
                }
                corners[index] = *id;
            }
            let [a, b, c, d] = corners;
            mb.quad(a, b, c, d);
        }
    }
}

#[test]
fn hull_and_spars_every_shred_is_attached_to_the_yard() {
    let mut mesh = Mb {
        verts: Vec::new(),
        idx: Vec::new(),
    };
    canvas(&mut mesh);
    assert!(mesh.verts.iter().any(|v| v.sway[0] > 0.75));
    let mut neighbors = vec![Vec::new(); mesh.verts.len()];
    for tri in mesh.idx.chunks_exact(3) {
        for j in 0..3 {
            neighbors[tri[j] as usize].push(tri[(j + 1) % 3] as usize);
        }
    }
    let mut visited = vec![false; mesh.verts.len()];
    let mut queue = vec![mesh.verts.iter().position(|v| v.sway[0] == 0.).unwrap()];
    while let Some(i) = queue.pop() {
        if !visited[i] {
            visited[i] = true;
            queue.extend_from_slice(&neighbors[i]);
        }
    }
    assert!(visited.iter().all(|&v| v));
}

// A pair of torn streamers wound around the fractured mainmast.
fn pennant(mb: &mut Mb) {
    let at = mast(0.962) - Vec3::X * 0.076;
    let base = mb.verts.len() as u32;
    const LENGTH: usize = 99;
    const WIDTH: usize = 19;
    let point = |u: f32, v: f32| {
        let t = u * (1. - 0.30 * (1. - (2. * v - 1.).abs()) + 0.034 * (41. * v).cos());
        at + vec3(
            -2.39 * t,
            0.296 * (0.5 - v) * (1. - 0.26 * u) + 0.185 * (6.31 * t).sin() - 0.077 * t
                + 0.054 * (17. * t).sin(),
            t * 0.33 + 0.21 * (10. * t).sin() + 0.098 * u * (11. * t + 3.5 * v).sin(),
        )
    };
    for i in 0..=LENGTH {
        let u = i as f32 / LENGTH as f32;
        for j in 0..=WIDTH {
            let v = j as f32 / WIDTH as f32;
            let n = (point(u + 0.001, v) - point(u - 0.001, v))
                .cross(point(u, v + 0.001) - point(u, v - 0.001))
                .try_normalize()
                .unwrap_or(Vec3::Z);
            let tint = if j < 2 || j > WIDTH - 2 {
                hex(0xd19356)
            } else {
                hex(0x168a8a)
            };
            mb.v(
                point(u, v),
                n,
                mul3(tint, 0.56 + 0.51 * fbm2(6. * u, 4. * v, 3, 37)),
                8.,
                [u * 0.93, SAIL, 1. - u, 0.],
            );
            if i > 0 && j > 0 && !(i > 41 && j == 9 || i > 63 && j == 4 || i > 87 && j == 14) {
                let k = base + (i * (WIDTH + 1) + j) as u32;
                let stride = WIDTH as u32 + 1;
                mb.quad(k - stride - 1, k - 1, k, k - stride);
            }
        }
    }
}

fn shrouds(mb: &mut Mb, side: f32) {
    let head = mast(0.749) + vec3(0., 0., 0.11 * side);
    let base = |u: f32| vec3(-1.91 + 1.29 * u, 0.56, 1.326 * side);
    let eye = |u: f32| base(u).lerp(head, 0.078);
    let curve = |u: f32| vec3(0.06 * u, -0.088 - 0.047 * u, 0.1 * side);
    let tab = |u: f32, t: f32| sag(eye(u), head, curve(u), t);
    // Broken deadeyes and four converging shrouds. The missing lanyard
    // has recoiled up the mast, with two ratlines hanging from it.
    for k in 0..4 {
        let u = k as f32 / 3.;
        let p = base(u);
        let q = eye(u);
        let d = (q - p).normalize();
        rod(
            mb,
            p - d * 0.135,
            p + d * 0.08,
            0.044,
            0.76,
            hex(0x765239),
            BRASS,
        );
        for c in [p + d * 0.046, q] {
            rod(
                mb,
                c - Vec3::Z * 0.031,
                c + Vec3::Z * 0.031,
                0.08,
                1.,
                hex(0x70412a),
                OAK,
            );
            hoop(mb, c, Vec3::Z, 0.073, 0.015);
        }
        for dx in [-0.035, 0., 0.035] {
            line(
                mb,
                p + d * 0.052 + Vec3::X * dx,
                q + Vec3::X * dx,
                Vec3::ZERO,
                0.009,
            );
        }
        if k == 2 && side > 0. {
            line(mb, tab(u, 0.43), head, vec3(0., -0.1, 0.08), 0.018);
            line(
                mb,
                tab(u, 0.43),
                tab(u, 0.43) + vec3(0.09, -0.72, 0.21),
                vec3(-0.093, 0., 0.11),
                0.016,
            );
        } else {
            line(mb, q, head, curve(u), 0.018);
        }
    }
    for i in 0..10 {
        let t = 0.081 * i as f32 + 0.038;
        if (i == 3 || i == 7) && side > 0. {
            continue;
        }
        for k in 0..3 {
            if side > 0. && t < 0.48 && k >= 1 {
                continue;
            }
            let a = tab(k as f32 / 3., t);
            let b = tab((k + 1) as f32 / 3., t);
            line(
                mb,
                a,
                b,
                -Vec3::Y * (0.024 + 0.018 * ((i + 2 * k) as f32 * 4.).sin()),
                0.009,
            );
        }
    }
}

pub(super) fn build(mb: &mut Mb) {
    let mut rng = Rng::new(97842);
    let wood = hex(0x835338);
    let green = hex(0x417865);
    let brass = hex(0xac7042);
    let axis = mast(1.) - mast(0.);
    rod(mb, mast(0.), mast(1.), 0.162, 0.589, wood, OAK);
    fracture(mb, mast(1.), axis, 0.097, 0.428, &mut rng);
    for t in [0.073, 0.231, 0.506, 0.726, 0.808, 0.948] {
        let r = 0.162 * (1. - 0.412 * t);
        hoop(mb, mast(t), axis, r, 0.017);
        hoop(mb, mast(t + 0.015), axis, r, 0.012);
        bind(mb, mast(t + 0.007), axis, r, 3);
    }
    let jib = yard(1.) - yard(0.);
    for i in 0..16 {
        let u = i as f32 / 16.;
        let v = u + 1. / 16.;
        let r = |x: f32| 0.056 + 0.039 * (x * PI).sin();
        rod(
            mb,
            yard(u),
            yard(v),
            r(u),
            r(v) / r(u),
            mul3(wood, rng.range(0.81, 1.12)),
            OAK,
        );
        let q = u + 0.029;
        bind(mb, yard(q), jib, r(q) + 0.006, 2);
        line(
            mb,
            yard(q) + Vec3::Z * r(q),
            fabric(q, 0.024),
            vec3(0.01, -0.004, 0.007),
            0.013,
        );
    }
    fracture(mb, yard(1.), jib, 0.057, 0.191, &mut rng);
    rod(mb, yard(0.), yard(-0.03), 0.058, 0.73, green, BRASS);
    bind(mb, yard(0.51), jib, 0.099, 7);
    line(mb, mast(0.945), yard(0.049), vec3(0., -0.14, -0.1), 0.019);
    line(mb, mast(0.941), yard(0.901), vec3(0., -0.38, 0.186), 0.026);
    line(mb, mast(0.951), yard(0.972), vec3(0., -0.84, 0.316), 0.012);
    line(
        mb,
        yard(0.016),
        vec3(-4.19, 3.19, -1.21),
        vec3(0.1, -0.13, -0.193),
        0.018,
    );
    line(
        mb,
        mast(0.817),
        vec3(-1.89, 0.55, -1.317),
        vec3(-0.69, -0.19, -0.323),
        0.018,
    );
    for side in [-1., 1.] {
        shrouds(mb, side);
    }
    pennant(mb);
    canvas(mb);

    // The foremast has split above its lower band. The detached spar
    // still hangs in its slings, braced across the submerged stem.
    let a = vec3(2.92, 0.49, 0.);
    let b = vec3(3.81, 2.83, -0.395);
    let stick = b - a;
    rod(mb, a, b, 0.144, 0.79, wood, OAK);
    fracture(mb, b, stick, 0.111, 0.482, &mut rng);
    for t in [0.147, 0.487, 0.883] {
        let p = a.lerp(b, t);
        let r = 0.149 * (1. - t * 0.217);
        bind(mb, p, stick, r, 4);
        hoop(mb, p + stick * 0.039, stick, r, 0.022);
    }
    let joint = a.lerp(b, 0.869);
    let loose = joint + vec3(0., 0., 0.181);
    let lower = vec3(5.63, 1.42, 0.184);
    let stub = loose.lerp(lower, -0.17);
    rod(mb, lower, stub, 0.081, 1.14, wood, OAK);
    fracture(mb, stub, stub - lower, 0.091, 0.227, &mut rng);
    bind(mb, loose, lower - loose, 0.103, 6);
    line(mb, mast(0.922), joint, vec3(0.028, -0.784, -0.165), 0.025);
    line(mb, joint, vec3(7.1, 2., 0.), vec3(0., -0.44, 0.069), 0.016);
    line(
        mb,
        joint,
        vec3(3.23, 1.25, 0.37),
        vec3(0.147, -0.12, 0.126),
        0.018,
    );
    let pulley = vec3(2.64, 2.19, -0.823);
    line(mb, joint, pulley, vec3(-0.048, -0.27, -0.08), 0.015);
    hoop(mb, pulley, Vec3::Z, 0.083, 0.025);
    rod(
        mb,
        pulley - Vec3::Z * 0.039,
        pulley + Vec3::Z * 0.039,
        0.061,
        1.,
        brass,
        BRASS,
    );
    line(
        mb,
        pulley,
        vec3(2.77, 0.61, -0.932),
        vec3(0.09, -0.14, -0.118),
        0.013,
    );
}
