//! Bluewater Shelf. Sculpted coral heads, fluted Tridacna and small living
//! calices. Each colony grows in a local frame on the finished reef.
use super::*;
use glam::vec3 as v;

type Dye = [f32; 3];
const MANTLE: f32 = 12.;
const TABLE: f32 = 14.;
const STAG: f32 = 15.;
const FLOWER: f32 = 16.;
const SPIRAL: f32 = 2.399963;

fn radial(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}

// Compact top-down index of the terrace caps. Sample the actual triangles
// so roots follow any later changes in the rock silhouettes.
struct Caps(HashMap<(i32, i32), Vec<[u32; 3]>>);
impl Caps {
    fn new(m: &Mb) -> Self {
        let mut bins = HashMap::<(i32, i32), Vec<[u32; 3]>>::new();
        for t in m.idx.chunks_exact(3) {
            let first = &m.verts[t[0] as usize];
            if first.col[3] != ROCK || first.pos[2] > -126. {
                continue;
            }
            let a = Vec3::from(first.pos);
            let b = Vec3::from(m.verts[t[1] as usize].pos);
            let c = Vec3::from(m.verts[t[2] as usize].pos);
            let lo = a.min(b).min(c).floor();
            let hi = a.max(b).max(c).floor();
            if hi.x < -22. || lo.x > 24. || hi.z < -198. {
                continue;
            }
            for x in lo.x as i32..=hi.x as i32 {
                for z in lo.z as i32..=hi.z as i32 {
                    bins.entry((x, z)).or_default().push([t[0], t[1], t[2]]);
                }
            }
        }
        Self(bins)
    }
    fn root(&self, m: &Mb, x: f32, z: f32) -> Vec3 {
        let mut y = atoll_height(x, z);
        if let Some(list) = self.0.get(&(x.floor() as i32, z.floor() as i32)) {
            for ids in list {
                let [a, b, c] = ids.map(|i| Vec3::from(m.verts[i as usize].pos));
                let u = b - a;
                let w = c - a;
                let det = u.x * w.z - w.x * u.z;
                if det.abs() < 0.000001 {
                    continue;
                }
                let s = ((x - a.x) * w.z - (z - a.z) * w.x) / det;
                let t = ((z - a.z) * u.x - (x - a.x) * u.z) / det;
                if s >= 0. && t >= 0. && s + t <= 1. {
                    y = y.max(a.y + u.y * s + w.y * t);
                }
            }
        }
        v(x, y, z)
    }
}

// Smooth the folds in parameter space, retaining the crisp silhouette.
fn sheet(m: &mut Mb, first: u32, rows: u32, cols: u32) {
    for i in 0..rows {
        for j in 0..cols {
            let k = first + i * cols + j;
            let p = |q: u32| Vec3::from(m.verts[q as usize].pos);
            let across = p(k + if j + 1 < cols { 1 } else { 0 }) - p(k - if j > 0 { 1 } else { 0 });
            let along =
                p(k + if i + 1 < rows { cols } else { 0 }) - p(k - if i > 0 { cols } else { 0 });
            let mut n = along.cross(across).try_normalize().unwrap_or(Vec3::Y);
            if n.dot(Vec3::from(m.verts[k as usize].nrm)) < 0. {
                n = -n;
            }
            m.verts[k as usize].nrm = n.to_array();
            if i + 1 < rows && j + 1 < cols {
                m.quad(k, k + cols, k + cols + 1, k + 1);
            }
        }
    }
}

// Overhangs, maroon coralline crust and green sponge growth. The same
// radial grid gives us contact points for the small living ledges below.
fn mound(m: &mut Mb, p: Vec3, axes: Vec3, phase: f32) {
    let show = p.x.abs() < 12. && p.z > -171.;
    let sides = if show { 32 } else { 16 };
    let first = m.verts.len() as u32;
    // Relative height, extent, exposure. Alternating hard lips and soft,
    // much darker undercuts help the silhouette read from side angles.
    let profile: [(f32, f32, f32); 18] = [
        (-1.15, 0.004, 0.08),
        (-0.94, 0.47, 0.10),
        (-0.73, 0.69, 0.15),
        (-0.57, 0.74, 0.09),
        (-0.43, 1.01, 0.49),
        (-0.30, 1.03, 0.72),
        (-0.21, 0.79, 0.22),
        (-0.09, 0.74, 0.14),
        (0.08, 0.99, 0.59),
        (0.16, 1.01, 0.83),
        (0.27, 0.76, 0.41),
        (0.43, 0.69, 0.21),
        (0.57, 0.88, 0.82),
        (0.66, 0.90, 0.95),
        (0.78, 0.71, 0.50),
        (0.86, 0.55, 0.64),
        (0.98, 0.34, 0.77),
        (1.01, 0.001, 0.49),
    ];
    let eggplant = hex(0x39233e);
    let wine = hex(0xbc4967);
    let patch = hex(0x248e7b);
    let ochre = hex(0xe79756);
    for (j, &(h, radius, light)) in profile.iter().enumerate() {
        for i in 0..=sides {
            let a = TAU * i as f32 / sides as f32;
            let face = radial(a);
            let groove = (a * 5. + h * 1.56 + phase).sin();
            let step = (a * 3. - h * 3.9 + phase * 1.8).cos();
            let pit = (a * 13. + h * 11. + 2. * phase).sin();
            let lobe = 0.95 + 0.113 * groove + 0.115 * step + 0.055 * pit;
            let lift = 0.107 * (2. * a + phase + h * 1.7).sin() + 0.045 * groove + 0.027 * pit;
            let q = p + (face * (radius * lobe) + Vec3::Y * (h + lift * radius)) * axes;
            let algae = fbm3(q * 2.25, 3, 119);
            let matrix = mix3(eggplant, wine, 0.21 + 0.71 * light);
            let bloom = mix3(matrix, patch, smoothstep(0.42, 0.58, algae + 0.083 * step));
            let hue = mix3(bloom, ochre, smoothstep(0.26, 0., algae + 0.09 * groove));
            let hue = mix3(hue, hex(0xffbc9d), (0.22 + 0.18 * pit) * light.powi(3));
            let hint = if j == 0 {
                -Vec3::Y
            } else if j + 1 == profile.len() {
                Vec3::Y
            } else {
                face
            };
            m.v(
                q,
                hint,
                mul3(hue, (0.33 + 0.76 * light) * (0.93 + 0.17 * pit)),
                TABLE,
                [0., 0., 0., 0.13 * light * light],
            );
        }
    }
    sheet(m, first, profile.len() as u32, sides + 1);
    if show {
        let size = axes.x.min(axes.z * 1.32);
        for (k, row) in [5, 9, 13, 7].into_iter().enumerate() {
            let a = phase + k as f32 * SPIRAL + p.x * 0.41;
            let i = ((a.rem_euclid(TAU) / TAU) * sides as f32) as u32;
            let q = Vec3::from(m.verts[(first + row * (sides + 1) + i) as usize].pos);
            let tint = [hex(0xed526e), hex(0xea853d), hex(0x9480df), hex(0xba4184)][k];
            if k == 3 {
                sponges(m, q, radial(a), size * 0.41, a, tint);
            } else {
                curls(
                    m,
                    q,
                    radial(a),
                    size * (0.35 + 0.12 * (a * 2.).cos()),
                    a,
                    tint,
                );
            }
        }
    }
}

// Cabbage corals grow in loose, shingled clusters on the edge of a ledge.
// The twisted basal ribs run down and back into the rock facade.
fn curls(m: &mut Mb, root: Vec3, out: Vec3, r: f32, phase: f32, dye: Dye) {
    let light = mix3(dye, hex(0xffd593), 0.78);
    for k in 0..3 {
        let yaw = (k as f32 - 1.) * 0.52 + 0.28 * phase.sin();
        let axis = Quat::from_rotation_y(yaw) * out;
        let side = axis.cross(Vec3::Y);
        let size = r * (0.81 + 0.24 * (phase + k as f32 * 2.6).cos());
        let base = root - out * r * 0.22 + Vec3::Y * ((k as f32 - 1.) * r * 0.22);
        let first = m.verts.len() as u32;
        for i in 0..16 {
            let a = 2.79 * (i as f32 / 15. - 0.5);
            let scallop = (a * 8. + phase + k as f32).sin();
            let fold = (a * 4. + phase).cos();
            let rib = 0.87 + 0.12 * fold + 0.086 * scallop;
            for j in 0..5 {
                let t = j as f32 * 0.25;
                let w = 0.62 * a.sin() * t;
                let h =
                    0.16 * t + (0.19 + 0.18 * fold + 0.11 * scallop) * t * t * t + w * yaw * 0.31;
                let d = t * (0.39 + a.cos() * 0.85);
                let p = base + (axis * d + side * w + Vec3::Y * h) * size * rib;
                let color = mix3(mul3(dye, 0.29 + 0.7 * t + 0.15 * scallop), light, t.powi(8));
                m.v(p, Vec3::Y, color, TABLE, [0., 0., 0., 0.73 * t.powi(6)]);
            }
        }
        sheet(m, first, 16, 5);
    }
}

// Irregular little bouquets of orange and plum tube sponges. Hollow cups
// and a bright rolled lip remain legible in the shadow below each tier.
fn sponges(m: &mut Mb, root: Vec3, out: Vec3, r: f32, phase: f32, dye: Dye) {
    let ash = mul3(dye, 0.078);
    let rim = mix3(dye, hex(0xffcf6c), 0.84);
    for k in 0..5 {
        let d = radial(phase + SPIRAL * k as f32);
        let base = root + (d * 0.19 - out * 0.176 - Vec3::Y * 0.14) * r;
        let axis = (Vec3::Y + out * 0.91 + d * 0.52).normalize();
        let side = axis.any_orthonormal_vector();
        let u = axis.cross(side);
        let h = r * (0.73 + 0.29 * (phase + k as f32 * 1.94).cos());
        let first = m.verts.len() as u32;
        for j in 0..=8 {
            let a = TAU * j as f32 / 8.;
            let n = side * a.cos() + u * a.sin();
            let flare = 1. + 0.094 * (a * 3. + phase).sin();
            for (t, width, shade, color, glow) in [
                (0., 0.11, n, ash, 0.),
                (0.49, 0.178, n, dye, 0.18),
                (0.94, 0.132, n, dye, 0.44),
                (1., 0.158, axis, rim, 0.89),
                (1., 0.112, axis, dye, 0.58),
                (0.64, 0.026, -n, ash, 0.03),
            ] {
                let q = base + axis * (h * t) + n * (r * width * flare);
                m.v(q, shade, color, STAG, [0., 0., 0., glow]);
            }
        }
        sheet(m, first, 9, 6);
    }
}

fn flower(m: &mut Mb, p: Vec3, n: Vec3, r: f32, phase: f32, dye: Dye) {
    let u = n.any_orthonormal_vector();
    let w = n.cross(u);
    let tip = mix3(dye, hex(0xfff5c5), 0.79);
    let center = m.v(p, n, mul3(dye, 0.34), FLOWER, [0., 0., 0., 0.06]);
    for k in 0..8 {
        let a = k as f32 * TAU / 8. + phase;
        let dir = u * a.cos() + w * a.sin();
        let side = n.cross(dir);
        let head = p + (dir * 0.86 + n * (0.72 + 0.25 * (phase + a * 3.).sin())) * r;
        let mid = p + (dir * 0.57 + n * 0.28) * r;
        let first = m.verts.len() as u32;
        m.v(
            mid + side * r * 0.23,
            (n + side * 0.7).normalize(),
            dye,
            FLOWER,
            [0., 0., 0., 0.27],
        );
        m.v(
            mid - side * r * 0.23,
            (n - side * 0.7).normalize(),
            dye,
            FLOWER,
            [0., 0., 0., 0.27],
        );
        m.v(
            head,
            (n - dir * 0.52).normalize(),
            tip,
            FLOWER,
            [0., 0., 0., 1.],
        );
        m.quad(center, first, first + 2, first + 1);
    }
}

// The two heavy valves meet along the keel. Above the scallops a separate
// mantle turns back on itself and dips toward a narrow, shaded opening.
fn clam(m: &mut Mb, p: Vec3, r: f32, yaw: f32, phase: f32, hero: bool) {
    let along = radial(yaw);
    let cross = along.cross(Vec3::Y);
    let local = |x: f32, y: f32, z: f32| p + r * (along * x + Vec3::Y * y + cross * z);
    let folds = |x: f32| (x * 17. + 0.51 * (x * 4. + phase).sin() + phase).cos();
    let shell = hex(0xffe2b7);
    let low = hex(0x835a4e);
    let dark = hex(0x180e64);
    let blue = mix3(hex(0x2650ed), hex(0x6d20d1), 0.5 + 0.49 * phase.cos());
    let cyan = hex(0x17f2ff);
    let rows = if hero { 145 } else { 89 };
    let cols = if hero { 23 } else { 16 };
    // Deep indigo floor in the gap between the mantles.
    let gap = m.verts.len() as u32;
    for i in 0..rows {
        let x = 2. * i as f32 / (rows - 1) as f32 - 1.;
        let bell = (1. - x * x).max(0.).sqrt();
        for side in [-1., 1.] {
            m.v(
                local(x, 0.39 + 0.139 * bell, side * 0.154 * bell),
                Vec3::Y,
                hex(0x080828),
                CORAL,
                [0.; 4],
            );
        }
    }
    sheet(m, gap, rows, 2);
    for side in [-1., 1.] {
        let first = m.verts.len() as u32;
        for i in 0..rows {
            let x = 2. * i as f32 / (rows - 1) as f32 - 1.;
            let bell = (1.002 - x * x).sqrt();
            let flute = folds(x);
            for j in 0..13 {
                let s = j as f32 / 12.;
                let lip = smoothstep(0.81, 1., s);
                let rib = (x * 83. + s * 2.36 + phase).cos();
                let b = 0.44 + 0.091 * flute + 0.021 * flute.abs() + 0.009 * (19. * s + x).sin();
                let z = side * bell * (0.02 + (s * 1.67).sin() * b - 0.098 * lip);
                let y = lerp(-0.07, 0.39 + bell * (0.32 + 0.105 * flute), s) + 0.01 * rib;
                let dye = mix3(low, shell, smoothstep(0.12, 0.95, s));
                m.v(
                    local(x * (0.76 + 0.24 * s), y, z),
                    cross * side,
                    mul3(dye, 0.85 + 0.19 * flute + 0.058 * rib),
                    CORAL,
                    [0.; 4],
                );
            }
        }
        sheet(m, first, rows, 13);
        let tissue = m.verts.len() as u32;
        for i in 0..rows {
            let x = 2. * i as f32 / (rows - 1) as f32 - 1.;
            let bell = (1.002 - x * x).sqrt();
            let flute = folds(x);
            for j in 0..cols {
                let t = j as f32 / (cols - 1) as f32;
                let margin = smoothstep(0.82, 1., t);
                let wave = flute + 0.16 * (x * 38. + phase + t * 2.).sin();
                let inner = 0.027 + 0.05 * (1. - smoothstep(0., 0.28, (x + 0.32).abs()));
                let z = side * bell * lerp(inner, 0.594 + 0.114 * wave, t);
                let rise = 0.168 * (t * TAU * 0.49).sin() + 0.105 * wave * t;
                let y = 0.39
                    + bell * (0.255 + rise - 0.126 * margin)
                    + 0.012 * (x * 48. + t * 4.).sin();
                let veins =
                    (x * 49. + 3.2 * (t * 4. + phase).sin() + 3. * flute + 1.48 * side).cos();
                let maze = (t * 33. + 4. * (11. * x + t * 4.).sin() + 1.17 * veins).sin();
                let pool = smoothstep(0.17, 0.94, 0.56 * veins + 0.62 * maze);
                let rim = 0.83 * smoothstep(0.88, 1., t);
                let moss = mix3(blue, hex(0x036c9e), 0.46 + 0.44 * flute);
                let skin = mix3(
                    mix3(dark, moss, smoothstep(0., 0.164, t)),
                    cyan,
                    pool.max(rim),
                );
                let speck = 0.68 * smoothstep(0.47, 0.9, veins * maze);
                let dye = mix3(skin, hex(0x92ffdd), speck);
                m.v(
                    local(x, y, z),
                    Vec3::Y,
                    dye,
                    MANTLE,
                    [0.011 * t * t, phase, 0.79, t],
                );
            }
        }
        sheet(m, tissue, rows, cols);
    }
    // One dark exhalant opening with a turquoise rolled lip.
    let start = m.verts.len() as u32;
    for j in 0..33 {
        let a = TAU * j as f32 / 32.;
        for (s, y, c) in [
            (1., 0.598, blue),
            (0.89, 0.736, cyan),
            (0.71, 0.748, blue),
            (0.56, 0.62, dark),
            (0.003, 0.56, hex(0x050b2d)),
        ] {
            let q = local(-0.32 + s * a.cos() * 0.108, y, s * a.sin() * 0.086);
            m.v(q, Vec3::Y, c, MANTLE, [0., 0., 0., s * 0.74]);
        }
    }
    sheet(m, start, 33, 5);
}

fn porcelain(m: &mut Mb, base: Vec3, r: f32, dye: Dye, phase: f32, turns: f32) {
    // Continuous overlapping, ascending lip. Concentric folds converge
    // near the calyx and separate into thin ruffled steps at its margin.
    let first = m.verts.len() as u32;
    let wall = base.x.abs() > 12. || base.z < -178.;
    let rows = (turns * if wall { 42. } else { 61. }) as u32 + 1;
    let cols = if wall { 7 } else { 10 };
    let edge = mix3(dye, hex(0xffdbad), 0.85);
    for i in 0..rows {
        let s = i as f32 / (rows - 1) as f32;
        let a = phase + s * TAU * turns;
        let flute = (a * 5. + 0.78 * (a * 3.).cos()).sin();
        let rim = (a * 18. + phase).sin();
        let size = (0.61 + 0.37 * (s * 3.55 + 0.52).sin()) * (1. + 0.125 * flute + 0.051 * rim);
        for j in 0..cols {
            let t = j as f32 / (cols - 1) as f32;
            let angle = a + 0.21 * t;
            let q = radial(angle) * size * t;
            let curl = t.powi(3) * (0.144 + 0.066 * flute + 0.022 * rim);
            let lift = s * 0.227 * turns + curl + q.x * 0.11;
            let p = base + (q + Vec3::Y * lift) * r;
            let col = mix3(mul3(dye, 0.42 + 0.6 * t), edge, smoothstep(0.79, 1., t));
            let grooves = 0.87 + 0.16 * (angle * 44. + 1.2 * t).sin() + 0.036 * rim;
            m.v(
                p,
                Vec3::Y,
                mul3(col, grooves),
                TABLE,
                [0., 0., 0., t * t * t],
            );
        }
    }
    sheet(m, first, rows, cols);
    for j in (3..rows - 2).step_by(if wall { 7 } else { 3 }) {
        let node = m.verts[(first + j * cols + cols - 2) as usize];
        flower(
            m,
            Vec3::from(node.pos),
            Vec3::from(node.nrm),
            r * 0.033,
            phase + j as f32,
            dye,
        );
    }
    tube(
        m,
        &[
            base - Vec3::Y * r * 0.17,
            base + Vec3::Y * r * turns * 0.228,
        ],
        &[r * 0.16, r * 0.078],
        8,
        &|f| mul3(dye, 0.49 + 0.32 * f),
        TABLE,
        &|f| [0., 0., 0., 0.18 * f],
        true,
    );
}

// A corymbose colony grows up, then out into a broad uneven table. Short
// coral fingers ramify around its rim. Each terminates in a pale corallite.
fn table(m: &mut Mb, rng: &mut Rng, p: Vec3, r: f32, dye: Dye, phase: f32) {
    let crown = p + Vec3::Y * r * 0.48;
    let light = mix3(dye, hex(0xfff3d7), 0.85);
    let base = mul3(dye, 0.41);
    tube(
        m,
        &[p - Vec3::Y * r * 0.13, p + Vec3::Y * r * 0.19, crown],
        &[r * 0.19, r * 0.115, r * 0.23],
        10,
        &|f| mix3(base, dye, f),
        TABLE,
        &|_| [0.; 4],
        true,
    );
    let point = |u: f32, a: f32| {
        let swell = 1. + 0.123 * (a * 5. + phase).sin() + 0.072 * (a * 8.).cos();
        let q = radial(a) * u * swell;
        let y = 0.16 * q.z + 0.08 * q.x + 0.063 * u * (a * 6. + phase).cos() - 0.107 * u * u;
        crown + r * (q + Vec3::Y * y)
    };
    let first = m.verts.len() as u32;
    for i in 0..65 {
        let a = TAU * i as f32 / 64.;
        for j in 0..10 {
            let u = j as f32 / 9.;
            let tint = mix3(dye, light, smoothstep(0.74, 1., u) * 0.74);
            m.v(
                point(u, a),
                Vec3::Y,
                mul3(tint, 0.67 + 0.21 * (a * 17. + u).cos()),
                TABLE,
                [0., 0., 0., u.powi(4)],
            );
        }
    }
    sheet(m, first, 65, 10);
    for j in 0..13 {
        let a = j as f32 * SPIRAL + phase;
        let start = p + Vec3::Y * r * 0.19;
        let end = point(0.96, a);
        tube(
            m,
            &[start, point(0.63, a) - Vec3::Y * r * 0.067, end],
            &[0.083 * r, 0.059 * r, 0.026 * r],
            5,
            &|f| mix3(base, dye, f),
            TABLE,
            &|_| [0.; 4],
            true,
        );
    }
    let tips = if p.x.abs() > 12. || p.z < -178. {
        61
    } else {
        111
    };
    for j in 0..tips {
        let a = j as f32 * SPIRAL + phase + rng.sym() * 0.049;
        let u = ((j as f32 + 0.39) / tips as f32).sqrt();
        let root = point(u, a) - Vec3::Y * 0.016 * r;
        let up = Vec3::Y + radial(a) * (u * u * 0.69);
        let h = r * rng.range(0.063, 0.203);
        let w = rng.range(0.014, 0.046) * r;
        let tip = root + up * h;
        tube(
            m,
            &[root, root + up * h * 0.64, tip],
            &[w, w * 0.78, w * 0.51],
            5,
            &|f| mix3(dye, light, 0.82 * f * f),
            STAG,
            &|t| [0., 0., 0., t * t],
            true,
        );
        if j % 4 == 0 {
            flower(m, tip, up.normalize(), r * 0.039, a, dye);
        }
    }
}

fn antlers(m: &mut Mb, rng: &mut Rng, p: Vec3, h: f32, dye: Dye, phase: f32) {
    let snow = mix3(dye, hex(0xfff6cf), 0.93);
    let base = mul3(dye, 0.48);
    let arms = if p.x.abs() > 12. || p.z < -178. {
        7
    } else {
        13
    };
    for i in 0..arms {
        let a = i as f32 * SPIRAL + phase;
        let dir = radial(a);
        let spread = (i as f32 / arms as f32).sqrt();
        let height = h * (1. - spread * 0.56) * rng.range(0.62, 1.);
        let root = p - Vec3::Y * h * 0.073;
        let up = Vec3::Y * height;
        let arm = dir * spread * h * 0.57;
        let points = [
            root,
            p + up * 0.19 + arm * 0.18,
            p + up * 0.42 + arm * 0.74,
            p + up * 0.74 + arm * 0.91,
            p + up + arm,
        ];
        tube(
            m,
            &points,
            &[h * 0.055, h * 0.048, h * 0.038, h * 0.021, h * 0.009],
            6,
            &|t| mix3(mix3(base, dye, t), snow, t.powi(5)),
            STAG,
            &|t| [0., 0., 0., t.powi(4)],
            true,
        );
        for j in 0..8 {
            let q = points[1 + j / 3];
            let normal = radial(a + j as f32 * SPIRAL);
            let up = Vec3::Y * h * rng.range(0.104, 0.26);
            let arm = normal * h * rng.range(0.067, 0.19);
            let joint = q + up * 0.32 + arm * 0.74;
            let tip = q + up + arm;
            tube(
                m,
                &[q, joint, tip],
                &[h * 0.024, h * 0.019, h * 0.009],
                5,
                &|t| mix3(dye, snow, t * t),
                STAG,
                &|t| [0., 0., 0., t * t],
                true,
            );
            let fork = joint + up * 0.66 - normal * h * 0.042;
            tube(
                m,
                &[joint, fork],
                &[0.014 * h, 0.006 * h],
                4,
                &|t| mix3(dye, snow, t),
                STAG,
                &|t| [0., 0., 0., t],
                true,
            );
            if j % 4 == 0 {
                flower(m, tip, Vec3::Y, h * 0.023, a, dye);
            }
        }
    }
}

// A lacy pink or lilac fan. Open cells separate the vertical veins. Sway
// is evaluated once per vertex using the same spatial field on each tier.
fn fan(m: &mut Mb, rng: &mut Rng, p: Vec3, h: f32, yaw: f32, dye: Dye) {
    let first = m.verts.len() as u32;
    let phase = rng.range(0., TAU);
    let x = radial(yaw);
    let n = x.cross(Vec3::Y);
    let edge = mix3(dye, hex(0xffcf9f), 0.61);
    let stalk = mul3(dye, 0.39);
    let cols = 61;
    let rows = 24;
    for i in 0..rows {
        let t = i as f32 / (rows - 1) as f32;
        for j in 0..cols {
            let u = j as f32 / (cols - 1) as f32;
            let a = (u - 0.5) * 2.32 + 0.085 * phase.sin();
            let lobes = 0.084 * (a * 9. + phase).cos() + 0.043 * (a * 23. + phase).sin();
            let spread = 0.94 + lobes * t - 0.09 * a.abs();
            let sway = 0.094 * (a * 5. + phase).sin() + 0.074 * (4.73 * t + phase).cos();
            let axis = x * (a.sin() * 0.83) + Vec3::Y * (a.cos() + 0.14 * a.abs()) + n * sway;
            let pos = p + h * (axis * spread * t + Vec3::Y * 0.051);
            let tint = mix3(mix3(stalk, dye, t.sqrt()), edge, t.powi(6));
            let bright = 0.56 + 0.39 * (a * 32. + phase + t * 4.).cos().abs() + 0.19 * rng.f32();
            let k = m.v(
                pos,
                (n + 0.23 * x * (a * 5. + t).cos()).normalize(),
                mul3(tint, bright),
                TABLE,
                [0.; 4],
            );
            if i > 0 && j > 0 {
                let open = i > 4 && j % 5 != 0 && j % 5 != 1 && i % 4 != 0 && rng.chance(0.71);
                if !open {
                    m.quad(k - cols - 1, k - cols, k, k - 1);
                }
            }
        }
    }
    tube(
        m,
        &[p - Vec3::Y * h * 0.06, p + Vec3::Y * h * 0.089],
        &[h * 0.048, h * 0.018],
        7,
        &|_| stalk,
        TABLE,
        &|_| [0.; 4],
        true,
    );
    for j in (0..cols).step_by(5) {
        let mut path = Vec::new();
        let mut width = Vec::new();
        for i in (0..rows).step_by(2) {
            let q = Vec3::from(m.verts[(first + i * cols + j) as usize].pos);
            let t = i as f32 / (rows - 1) as f32;
            path.push(q);
            width.push(h * (0.012 - 0.007 * t));
            if i > 10 && i % 4 == 2 {
                flower(m, q, n, h * 0.016, phase + j as f32, edge);
            }
        }
        tube(
            m,
            &path,
            &width,
            5,
            &|t| mix3(stalk, edge, t),
            TABLE,
            &|_| [0.; 4],
            true,
        );
    }
    for vtx in &mut m.verts[first as usize..] {
        let t = saturate((vtx.pos[1] - p.y) / h);
        vtx.sway = [0.095 * t * t * h, phase, 0.63, t.powi(3)];
    }
}

fn turf(m: &mut Mb, bed: &Caps, rng: &mut Rng, p: Vec3, r: f32) {
    let gold = mix3(hex(0xf6942b), hex(0xd3ef77), rng.f32());
    for j in 0..39 {
        let a = j as f32 * SPIRAL;
        let q = p + radial(a) * r * rng.f32();
        let root = bed.root(m, q.x, q.z) - Vec3::Y * 0.082;
        let h = rng.range(0.13, 0.53) * r;
        let dir = radial(a + 0.33);
        let path: [Vec3; 7] = std::array::from_fn(|i| {
            let t = i as f32 / 6.;
            root + (Vec3::Y * t + dir * 0.54 * t * t + Vec3::X * (0.17 * t * (a + t * 6.).cos()))
                * h
        });
        ribbon(
            m,
            &path,
            &|t| 0.055 * (1. - 0.93 * t.powi(4)),
            &|t| radial(a + t * 1.76),
            &|t| mix3(hex(0x186955), gold, t * t),
            &|t| [h * t * t * 0.18, a, 1., 0.],
        );
    }
}

// Bommies occupy the sides of the swim lanes. Gently bend only the last
// part of any branch that leans into the route, allowing for maximum sway.
fn contain(m: &mut Mb, start: usize, x: f32, z: f32) {
    fn ease(t: f32, lo: f32, hi: f32) -> f32 {
        let d = 0.27;
        if t < lo + d {
            lo + d * d / (lo + 2. * d - t)
        } else if t > hi - d {
            hi - d * d / (t - hi + 2. * d)
        } else {
            t
        }
    }
    let (lo, hi, far, near) = if x < -12. {
        (-25., -14.14, -196., -132.)
    } else if x > 12. {
        (12.55, 25., -196., -132.)
    } else if z < -188. {
        (-8.86, 11.66, -196., -188.44)
    } else if z < -166. {
        if x < 0. {
            (-9., -2.74, -170.74, -166.24)
        } else {
            (2.41, 8.95, -170.74, -166.24)
        }
    } else if z < -158. {
        if x < 0. {
            (-9.02, -7.64, -166.26, -157.86)
        } else {
            (7.42, 13.9, -166.26, -157.86)
        }
    } else if z < -151. {
        if x < 0. {
            (-8.96, -2.83, -157.83, -153.31)
        } else if x > 5. {
            (6.32, 12.1, -157.81, -153.3)
        } else {
            (2.41, 4.37, -157.81, -153.3)
        }
    } else {
        if x < 0. {
            (-8.96, -2.83, -148.66, -133.)
        } else {
            (2.38, 11.5, -148.66, -133.)
        }
    };
    for vert in &mut m.verts[start..] {
        vert.pos[0] = ease(vert.pos[0], lo, hi);
        vert.pos[2] = ease(vert.pos[2], far, near);
    }
}

fn colony(m: &mut Mb, bed: &Caps, rng: &mut Rng, site: (f32, f32, f32), i: usize, tier: usize) {
    let (x, z, r) = site;
    let first = m.verts.len();
    let p = bed.root(m, x, z);
    if p.y > 4. {
        return;
    }
    let yaw = if z > -167. {
        if i == 2 && tier == 0 {
            0.46
        } else if i == 0 && tier == 0 {
            0.17
        } else {
            0.49 * x.signum() + 0.31 * rng.sym()
        }
    } else {
        rng.range(-1.1, 1.1)
    };
    let palette = [
        hex(0xec5161),
        hex(0xbb6adf),
        hex(0xff833e),
        hex(0xdd478b),
        hex(0x9893ed),
        hex(0xffad60),
    ];
    let phase = rng.range(0., TAU);
    let scale = if tier == 0 { 0.72 } else { 0.42 };
    let lip = p + Vec3::Y * r * scale;
    mound(m, p, v(0.79, scale * 1.12, 0.74) * r, phase);
    let side = radial(yaw);
    let face = side.cross(Vec3::Y);
    let pivot = lip - Vec3::Y * 0.22 * r;
    if tier == 0 || i % 2 == 0 {
        fan(
            m,
            rng,
            pivot - face * r * 0.24,
            r * if tier == 0 { 1.91 } else { 1.34 },
            yaw,
            palette[i % 6],
        );
    }
    if tier == 0 || i % 2 == 1 {
        antlers(
            m,
            rng,
            pivot + side * r * 0.27,
            r * if tier == 0 { 1.35 } else { 1.05 },
            palette[(i + 2) % 6],
            phase,
        );
    }
    if tier < 2 {
        table(
            m,
            rng,
            pivot - side * r * 0.25,
            r * 0.74,
            palette[(i + 1) % 6],
            phase,
        );
    }
    let low = p + face * r * 0.51;
    mound(m, low, v(0.58, 0.39, 0.52) * r, phase + 1.54);
    porcelain(
        m,
        low + Vec3::Y * r * 0.22,
        r * 0.62,
        palette[(i + 4) % 6],
        phase,
        2.61,
    );
    if tier == 0 {
        let north = p + side * r * 0.75;
        mound(m, north, v(0.47, 0.64, 0.48) * r, phase + 2.51);
        table(
            m,
            rng,
            north + Vec3::Y * r * 0.44,
            r * 0.47,
            palette[(i + 3) % 6],
            phase + 0.8,
        );
        porcelain(
            m,
            p + Vec3::Y * r * 0.1 - side * r * 0.58,
            r * 0.47,
            palette[(i + 5) % 6],
            phase + 1.3,
            1.82,
        );
        turf(m, bed, rng, p + side * r * 0.75, r * 0.74);
    }
    turf(m, bed, rng, p + face * r * 0.89, r * 0.62);
    contain(m, first, x, z);
}

// Pocket reefs on the exposed limestone. Sample the cap separately for
// each rooted patch, so the plants step down the ledges with the stone.
fn skirts(m: &mut Mb, bed: &Caps, seed: u64) {
    let mut rng = Rng::new(seed ^ 0xfa9404);
    let colors = [
        hex(0xef4263),
        hex(0xef7636),
        hex(0xa345a6),
        hex(0xf58368),
        hex(0xc0517e),
        hex(0x9d72db),
        hex(0xf6b340),
        hex(0xcf4061),
    ];
    // Heights are deliberate. Tall colonies run down the outside of the
    // clam beds while the saddle between buoy and diver stays open.
    for (i, (x, z, size, yaw)) in [
        (-5.40, -156.04, 2.13, -0.60),
        (-5.92, -155.28, 1.42, -0.13),
        (4.04, -155.66, 2.53, -0.52),
        (6.84, -157.43, 2.27, 0.82),
        (-8.62, -160.74, 1.27, 0.74),
        (-8.46, -163.58, 1.18, 0.19),
        (8.33, -161.66, 2.21, 0.87),
        (9.46, -160.37, 1.57, 1.29),
        (5.53, -167.33, 1.26, 0.19),
        (7.18, -166.87, 1.93, 0.78),
        (-6.14, -167.46, 1.57, -0.84),
        (-7.95, -154.65, 1.31, 0.61),
        (-4.19, -144.75, 1.67, -0.41),
        (-6.42, -143.6, 1.81, 0.86),
        (7.26, -145.38, 1.79, 1.54),
        (13.07, -155.81, 1.94, 0.52),
    ]
    .into_iter()
    .enumerate()
    {
        let start = m.verts.len();
        let mut p = bed.root(m, x, z);
        if i == 2 {
            // A smaller fan nestles into the high side of the second
            // clam's support, just outside the view toward Skipper.
            let h = (-4.17 - p.y).max(0.34);
            mound(m, p, v(0.77, h * 1.1, 0.75), 1.02);
            p.y += h;
        }
        let col = colors[(i * 3) % 8];
        fan(m, &mut rng, p - Vec3::Y * 0.06, size, yaw, col);
        let out = radial(yaw).cross(Vec3::Y);
        curls(m, p, out, size * 0.42, yaw, colors[(i + 2) % 8]);
        sponges(m, p, out, size * 0.28, yaw, colors[(i + 1) % 8]);
        contain(m, start, x, z);
    }

    // Smaller uneven colonies trail down the slopes in different
    // directions. A wine-coloured crust, tapering grass and small petal
    // polyps stitch each of the lower ledges into the colony above it.
    for (i, (x, z, r)) in [
        (-5.42, -155.47, 0.67),
        (-5.24, -155.23, 0.58),
        (-4.98, -155.05, 0.45),
        (-5.72, -154.42, 0.44),
        (-5.64, -154.11, 0.30),
        (-5.9, -156.14, 0.45),
        (-7.66, -156.27, 0.74),
        (-7.83, -154.11, 0.67),
        (-8.4, -154.59, 0.58),
        (-8.71, -160.2, 0.40),
        (-8.64, -159.68, 0.36),
        (-8.74, -161.13, 0.46),
        (-8.46, -161.89, 0.53),
        (-8.68, -163.63, 0.58),
        (-8.18, -164.47, 0.63),
        (6.62, -154.74, 0.63),
        (6.77, -156.97, 0.76),
        (6.64, -156.21, 0.41),
        (7.48, -155.16, 0.57),
        (8.31, -160.41, 0.66),
        (8.74, -160.93, 0.64),
        (8.83, -161.3, 0.38),
        (8.49, -162.88, 0.62),
        (8.29, -163.86, 0.38),
        (9.69, -159.15, 0.59),
        (10.02, -159.48, 0.46),
        (10.48, -160.33, 0.54),
        (10.02, -164.61, 0.52),
        (10.36, -164.62, 0.31),
        (5.38, -167.96, 0.46),
        (5.62, -168.22, 0.28),
        (6.28, -166.74, 0.57),
        (6.68, -166.61, 0.49),
        (7.66, -166.79, 0.55),
        (8.04, -167.41, 0.48),
        (-7.67, -167.88, 0.42),
        (-6.55, -167.41, 0.63),
        (-6.03, -167.27, 0.45),
        (-5.76, -167.17, 0.53),
        (-5.47, -167.57, 0.38),
        (12.68, -155.17, 0.65),
        (12.89, -154.28, 0.64),
        (13.24, -154.61, 0.48),
        (13.51, -151.41, 0.78),
        (13.95, -151.16, 0.46),
        (14.36, -151.28, 0.54),
        (-6.47, -144.24, 0.51),
        (-6.76, -144.11, 0.53),
        (-6.6, -143.27, 0.57),
        (-5.57, -146.19, 0.39),
        (-5.08, -146.26, 0.49),
        (6.74, -145.41, 0.68),
        (6.64, -144.71, 0.81),
        (6.75, -143.71, 0.49),
        (9.79, -146.13, 0.66),
    ]
    .into_iter()
    .enumerate()
    {
        let start = m.verts.len();
        let p = bed.root(m, x, z) - Vec3::Y * 0.048;
        let yaw = if x < -7. {
            1.93
        } else if x < 0. {
            0.73
        } else {
            2.52
        };
        let phase = rng.range(0., TAU);
        let face = radial(yaw + 0.68 * rng.sym());
        let col = colors[(i * 3) % 8];
        curls(m, p, face, r, phase, col);
        if i % 3 != 1 {
            sponges(m, p, face, r * 0.72, phase, colors[(i + 3) % 8]);
        }
        for j in 0..17 {
            let a = j as f32 * SPIRAL + phase;
            let q = p + radial(a) * r * rng.f32() * 0.61;
            let foot = bed.root(m, q.x, q.z);
            let dir = radial(a + 0.96);
            let w = rng.range(0.12, 0.71) * r;
            let tip = foot + (dir * 0.42 + Vec3::Y) * w;
            if j % 4 == 0 {
                flower(m, foot, Vec3::Y, w * 0.52, phase, col);
            } else {
                let path = [
                    foot - Vec3::Y * 0.036,
                    foot + (Vec3::Y * 0.38 + dir * 0.07) * w,
                    foot + (Vec3::Y * 0.76 + dir * 0.18) * w,
                    tip,
                ];
                ribbon(
                    m,
                    &path,
                    &|t| 0.093 * r * (1. - 0.91 * t.powi(3)),
                    &|t| radial(a + t * 1.36),
                    &|t| mix3(hex(0x14566b), hex(0x8fca5e), t * t),
                    &|t| [w * 0.14 * t * t, a, 0.68, 0.],
                );
            }
        }
        contain(m, start, x, z);
    }
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let first = m.verts.len();
    let cap = Caps::new(m);
    let mut rng = Rng::new(seed ^ 0x6a1964);
    let focal = [
        (-6.96, -155.24, 1.57),
        (6.99, -155.76, 1.72),
        (-8.08, -161.99, 1.48),
        (9.85, -162.55, 1.55),
        (-6.74, -168.6, 1.37),
        (6.86, -168.3, 1.26),
        (-5.14, -143.7, 1.49),
        (8.6, -144.36, 1.88),
        (13.62, -153.7, 1.62),
        (13.57, -175.3, 1.55),
        (-15.84, -171.9, 1.71),
        (-15.34, -149.65, 1.75),
    ];
    let bank = [
        (-15.4, -141.5, 1.43),
        (-8.38, -146.81, 1.14),
        (4.36, -146.2, 1.57),
        (-15.89, -155.21, 1.71),
        (-8.31, -158.65, 0.87),
        (9.13, -157.24, 1.21),
        (10.28, -149.4, 1.52),
        (15.45, -146.94, 1.71),
        (-8.35, -165.22, 1.26),
        (8.26, -165.47, 1.16),
        (12.8, -167.3, 1.14),
        (-4.18, -168.12, 0.86),
        (4.1, -168.36, 0.89),
        (-15.14, -162.81, 1.37),
        (13.51, -159.15, 1.35),
        (15.7, -163.77, 1.51),
        (-15.31, -166.69, 1.22),
        (-15.18, -177.47, 1.31),
        (16.38, -171.11, 1.74),
        (14.38, -179.25, 1.66),
        (-15.49, -182.4, 1.71),
        (14.13, -183.66, 1.62),
        (-15.31, -187.2, 1.37),
        (14.91, -188.77, 1.34),
        (-6.3, -190.83, 1.55),
        (7.63, -190.53, 1.54),
    ];
    for (i, &site) in focal.iter().enumerate() {
        colony(m, &cap, &mut rng, site, i, 0);
    }
    for (i, &site) in bank.iter().enumerate() {
        colony(m, &cap, &mut rng, site, i, 1);
    }
    for side in [-1., 1.] {
        for i in 0..16 {
            let x = side * rng.range(16.94, 19.9) + 0.51;
            let z = -137.5 - i as f32 * 3.53 + rng.sym() * 1.13;
            let r = rng.range(1.32, 2.21);
            colony(m, &cap, &mut rng, (x, z, r), i, 2);
        }
    }
    // Tridacna settle in a pocket at the crown, with the lower valves
    // buried in living limestone. Keep their lips visible from the aisle.
    for (i, (x, z, r, a)) in [
        (-4.41, -156.91, 1.19, -0.34),
        (3.36, -156.6, 0.83, 0.41),
        (8.66, -161.5, 1.01, 0.88),
        (-8.1, -160.18, 0.73, -1.29),
        (-5.03, -167.24, 0.78, -0.29),
        (5.14, -167.17, 0.68, 0.37),
        (-15.63, -154.12, 1.16, 1.11),
        (13.27, -173.45, 0.79, 1.16),
        (-6.7, -145.18, 0.71, 0.72),
        (7.71, -146.93, 0.94, 0.23),
        (-15.08, -179.58, 1.02, 1.32),
        (13.81, -185.34, 1.08, 1.41),
    ]
    .into_iter()
    .enumerate()
    {
        let start = m.verts.len();
        let p = cap.root(m, x, z);
        let height = if i == 0 {
            (-3.87 - p.y).max(0.33)
        } else if i == 1 {
            (-4.04 - p.y).max(0.32)
        } else {
            r * 0.46
        };
        let phase = rng.range(0., TAU);
        mound(m, p, v(1.04 * r, height * 1.12, r * 0.72), phase);
        clam(m, p + Vec3::Y * height, r, a, phase, i < 4);
        contain(m, start, x, z);
    }
    skirts(m, &cap, seed);
    debug_assert!(m.verts.len() - first < 925_000);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bluewater_corals_leave_both_channels_open() {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        build(&mut m, 7);
        eprintln!("Bluewater corals: {} vertices", m.verts.len());
        assert!(m.verts.len() < 925_000);
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for vertex in &m.verts {
            let p = Vec3::from(vertex.pos);
            assert!(p.is_finite() && Vec3::from(vertex.nrm).is_normalized());
            let w = vertex.sway[0];
            let left = p.x - w * 0.68;
            let right = p.x + w * 2.08;
            let back = p.z - w * 0.30;
            let front = p.z + w * 0.30;
            assert!(right < -13.5 || left > -9.5, "western route {p:?}");
            assert!(
                back > -143. || front < -170. || right < -2. || left > 2.,
                "central route {p:?}"
            );
            assert!(
                back > -149. || front < -153. || right < -13. || left > 4.,
                "crossing {p:?}"
            );
            assert!(
                back > -158. || front < -166. || right < -7. || left > -2.,
                "buoy {p:?}"
            );
            assert!(
                back > -158. || front < -165. || right < 1. || left > 7.,
                "lobster {p:?}"
            );
            assert!(
                back > -171. || front < -188. || right < -9. || left > 12.,
                "wreck {p:?}"
            );
        }
    }
}
