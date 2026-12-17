// Static geometry enters the renderer's ordinary sector and shadow passes.
// A shop is built from open wall segments. Its collision leaves the same
// space at the entrance, even where the road meets a sloping foundation.
fn panel(m: &mut Mesh, row: [Vec3; 4], col: Vec3, mat: f32) {
    let norm = (row[1] - row[0]).cross(row[3] - row[0]).normalize_or(Y);
    let k = m.vtx.len() as u32;
    for p in row {
        m.v(p, norm, col, mat, 0.94);
    }
    m.quad(k, k + 1, k + 2, k + 3);
}
fn plank(m: &mut Mesh, p: Vec3, x: Vec3, y: Vec3, z: Vec3, col: Vec3, mat: f32) {
    for (a, b, c) in [(x, y, z), (y, z, x), (z, x, y)] {
        let b = if a.cross(b).dot(c) < 0. { -b } else { b };
        for s in [1., -1.] {
            let q = p + c * s;
            let v = b * s;
            panel(
                m,
                [q - a - v, q + a - v, q + a + v, q - a + v],
                col * (0.94 + 0.06 * s),
                mat,
            )
        }
    }
}
// All dimensions are in local metres. A common mortar height clears the
// terrace's 24 mm of relief. The upturned stone shoulders *are* the joints,
// so there is no second layer of paving or hidden plane beneath them.
struct Paving {
    origin: Vec3,
    right: Vec3,
    forward: Vec3,
}
impl Paving {
    fn new(d: terrain::District) -> Self {
        let forward = [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][d.turn as usize % 4];
        Self {
            origin: d.p + Y * 0.033,
            right: Y.cross(forward),
            forward,
        }
    }
    fn at(&self, x: f32, z: f32) -> Vec3 {
        self.origin + self.right * x + self.forward * z
    }
    fn vertex(m: &mut Mesh, p: Vec3, n: Vec3, col: Vec3, ao: f32) -> u32 {
        let i = m.v(p, n, col, 4.25, ao);
        m.motion([36.25, 0., 0., 0.]);
        i
    }
    fn ashlar(&self, m: &mut Mesh, corners: [Vec3; 4], shade: Vec3, exposed: u8, rng: &mut Rng) {
        let center = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        let rise = rng.range(0.009, 0.014);
        let color = shade * rng.range(0.88, 1.09);
        let norm = (corners[1] - corners[0])
            .cross(corners[3] - corners[0])
            .normalize_or(Y);
        let base = m.vtx.len() as u32;
        for p in corners {
            Self::vertex(m, p, norm, shade * 0.54, 0.76);
        }
        // Chamfers vary independently. Only the inset points move, keeping
        // every outer edge straight and coincident with the next stone.
        for i in 0..4 {
            let a = corners[i];
            let slope = (a - center).normalize_or_zero();
            let forward = (corners[(i + 1) % 4] - a).normalize_or_zero();
            let back = (corners[(i + 3) % 4] - a).normalize_or_zero();
            let joint = rng.range(0.008, 0.014);
            let chip = rng.range(0.007, 0.030);
            let shoulder = a + (forward + back) * joint + Y * rise;
            let n = (norm + slope * 0.17).normalize_or(Y);
            for axis in [back, forward] {
                Self::vertex(m, shoulder + axis * chip, n, color * 1.065, 0.95);
            }
        }
        let top = Self::vertex(m, center + Y * (rise + 0.003), norm, color * 0.98, 1.);
        for i in 0..4u32 {
            let next = (i + 1) % 4;
            let a = base + i;
            let b = base + next;
            let u = base + 4 + i * 2;
            let v = base + 4 + next * 2;
            m.tri(a, u + 1, u);
            m.quad(a, b, v, u + 1);
            m.tri(top, u, u + 1);
            m.tri(top, u + 1, v);
            if exposed & (1 << i) != 0 {
                let p = corners[i as usize];
                let q = corners[next as usize];
                let side = (q - p).cross(Y).normalize_or(self.forward);
                let k = m.vtx.len() as u32;
                for point in [q, p, p - Y * 0.14, q - Y * 0.14] {
                    Self::vertex(m, point, side, shade * 0.64, 0.77);
                }
                m.quad(k, k + 1, k + 2, k + 3);
            }
        }
    }

    // A compass rose occupies a square opening in the quay pavement. Walk
    // around it and the brass-coloured stone points still meet the same rim.
    fn compass(&self, m: &mut Mesh, half: f32) {
        let slate = vec3(0.185, 0.254, 0.285);
        let cream = vec3(0.74, 0.664, 0.488);
        let ochre = vec3(0.517, 0.321, 0.142);
        let ring = |i: usize| {
            let a = (i % 32) as f32 * std::f32::consts::TAU / 32.;
            let (x, z) = a.sin_cos();
            let radius = match i % 8 {
                0 => 0.794,
                4 => 0.605,
                _ => 0.202,
            };
            let at = |r: f32, y: f32| self.at(half * x * r, half * z * r) + Y * y;
            [
                at(0.086, 0.013),
                at(radius, 0.013),
                at(0.818, 0.011),
                at(0.866, 0.012),
                at(0.954, 0.011),
                self.at(
                    half * (x / x.abs().max(z.abs())),
                    half * (z / x.abs().max(z.abs())),
                ),
            ]
        };
        for i in 0..32 {
            let a = ring(i);
            let b = ring(i + 1);
            let k = m.vtx.len() as u32;
            for p in [self.origin + Y * 0.015, a[0], b[0]] {
                Self::vertex(m, p, Y, ochre, 1.);
            }
            m.tri(k, k + 1, k + 2);
            for (j, shade) in [
                if i % 4 < 2 { cream } else { ochre },
                slate,
                cream,
                if i % 2 == 0 { ochre } else { slate },
                vec3(0.315, 0.35, 0.356),
            ]
            .into_iter()
            .enumerate()
            {
                let k = m.vtx.len() as u32;
                for p in [a[j], a[j + 1], b[j + 1], b[j]] {
                    Self::vertex(m, p, Y, shade, 0.96);
                }
                m.quad(k, k + 1, k + 2, k + 3);
            }
        }
    }

    // The fish faces the counter as you arrive from the beach. The square
    // replaces four courses of paving in each direction, like the compass.
    fn fish(&self, m: &mut Mesh, rng: &mut Rng) {
        let pattern = [
            b".............",
            b".............",
            b".....+++.....",
            b"....+##+.....",
            b"...####+...#+",
            b"..#######.##+",
            b".##.#######+.",
            b"+###########.",
            b".++++++++.##+",
            b"...###+....#+",
            b".....+.......",
            b".............",
            b".............",
        ];
        let coord = |i| (16. + 4. * i as f32 / pattern.len() as f32) / 3.;
        let point = |i, j| self.at(coord(i), coord(j));
        for (j, row) in pattern.iter().enumerate() {
            for (i, tile) in row.iter().enumerate() {
                let color = match tile {
                    b'#' => vec3(0.88, 0.79, 0.59),
                    b'+' => vec3(0.81, 0.45, 0.13),
                    _ => QUAY_BLUE,
                };
                self.ashlar(
                    m,
                    [
                        point(i, j),
                        point(i, j + 1),
                        point(i + 1, j + 1),
                        point(i + 1, j),
                    ],
                    color,
                    0,
                    rng,
                );
            }
        }
    }
}

const QUAY_BLUE: Vec3 = vec3(0.10, 0.275, 0.304);
const QUAY_SAND: Vec3 = vec3(0.71, 0.589, 0.384);

// A diagonal step pairs an outside corner with an inside one a course
// away. Draw only the outside tip inwards, where both edges are exposed.
// This leaves straight kerbs, square junctions and all mortar seams fixed,
// even when the neighbouring course has a different running bond.
fn kerb_offset(road: &[bool], side: usize, x: usize, z: usize) -> (f32, f32) {
    if x < 2 || z < 2 || x + 1 >= side || z + 1 >= side {
        return (0., 0.);
    }
    let cells = |i: usize| [road[i - side - 1], road[i - side], road[i - 1], road[i]];
    let i = z * side + x;
    let adjacent = cells(i);
    if adjacent.into_iter().filter(|&v| v).count() != 1 {
        return (0., 0.);
    }
    let [_, se, nw, ne] = adjacent;
    let east = se || ne;
    let north = nw || ne;
    let inside = |j| cells(j).into_iter().filter(|&v| v).count() == 3;
    if !inside(if east { i + 1 } else { i - 1 }) && !inside(if north { i + side } else { i - side })
    {
        return (0., 0.);
    }
    // Leave enough angle at the tip for the largest random chamfer.
    const EASE: f32 = 0.42 / 3.;
    (
        if east { EASE } else { -EASE },
        if north { EASE } else { -EASE },
    )
}

fn pave_streets(m: &mut Mesh, d: terrain::District, blocks: &[[f32; 4]]) {
    pave_courses(m, d, blocks, world::active().generator >= 13);
}

fn pave_courses(m: &mut Mesh, d: terrain::District, blocks: &[[f32; 4]], ease: bool) {
    // One cell is a third of a metre, the depth of a masonry course. First
    // join all the footprints, then find the outside kerb of their union.
    // Reserve a clear neighbourhood for every edge query, including the
    // extended farm approach on long castles such as seed 693417.
    let middle = blocks
        .iter()
        .flatten()
        .map(|v| (v.abs() * 3.).ceil() as usize + 6)
        .max()
        .unwrap_or(0)
        .max(30);
    let side = middle * 2;
    let coord = |i: usize| (i as f32 - middle as f32) / 3.;
    let mut road = vec![false; side * side];
    let mut bounds = [side, side, 0, 0];
    for rect in blocks {
        let [x0, z0, x1, z1] = rect.map(|v| (middle as f32 + (v * 3.).round()) as usize);
        bounds = [
            bounds[0].min(x0),
            bounds[1].min(z0),
            bounds[2].max(x1),
            bounds[3].max(z1),
        ];
        for z in z0..z1 {
            road[z * side + x0..z * side + x1].fill(true);
        }
    }
    let [xmin, zmin, xmax, zmax] = bounds;
    let paving = Paving::new(d);
    let corner = |x: usize, z: usize| {
        let (dx, dz) = if ease {
            kerb_offset(&road, side, x, z)
        } else {
            (0., 0.)
        };
        paving.at(coord(x) + dx, coord(z) + dz)
    };
    let quay = middle + 18; // east lane and cross street meet at (6, 6)
    let border = quay - 2..quay + 2;
    let market = d.kind == 1
        && (quay - 3..quay + 3).all(|z| (quay - 3..quay + 3).all(|x| road[z * side + x]));
    let mut cut = vec![(0u8, 0u8); side * side];
    for z in zmin..zmax {
        for x in xmin..xmax {
            let i = z * side + x;
            if !road[i] {
                continue;
            }
            let exposed = u8::from(!road[i - 1])
                | (u8::from(!road[i + side]) << 1)
                | (u8::from(!road[i + 1]) << 2)
                | (u8::from(!road[i - side]) << 3);
            let radius = |u: usize| u.abs_diff(middle).min((u + 1).abs_diff(middle));
            let ring = radius(x).max(radius(z));
            let finish = if exposed != 0 {
                2
            } else if market && border.contains(&x) && border.contains(&z) {
                0
            } else if market
                && (border.contains(&x) && z >= quay + 2
                    || border.contains(&z) && (middle + 9..quay - 2).contains(&x))
            {
                // A pair of blue courses follows the route in both directions.
                let lane = if x < quay - 2 { z } else { x };
                if lane == quay - 2 || lane == quay + 1 {
                    5
                } else {
                    6
                }
            } else if d.kind == 1 {
                match ring {
                    0..=3 => 0, // space for the compass
                    4 | 16 => 3,
                    5 | 15 => 4,
                    _ => 1,
                }
            } else {
                1
            };
            cut[i] = (finish, exposed);
        }
    }
    if d.kind == 1 {
        paving.compass(m, coord(middle + 4));
    }
    if market {
        paving.fish(m, &mut Rng::new(0x46495348));
    }
    let mut rng = Rng::new(world::key(
        world::active().seed,
        0x50415645,
        d.kind as i32,
        0,
        0,
    ));
    let body = match d.kind {
        0 => vec3(0.437, 0.42, 0.383),
        1 => vec3(0.546, 0.48, 0.383),
        _ => vec3(0.418, 0.346, 0.266),
    };
    for z in zmin..zmax {
        for x in xmin..xmax {
            let i = z * side + x;
            let (finish, exposed) = cut[i];
            if finish == 0 {
                continue;
            }
            let shade = match finish {
                2 => body.lerp(vec3(0.223, 0.244, 0.257), 0.55),
                3 => vec3(0.59, 0.405, 0.214),
                4 => vec3(0.23, 0.305, 0.345),
                5 => QUAY_BLUE,
                6 => QUAY_SAND,
                _ => body,
            };
            // Longer coping stones follow the kerb. Running bond in the
            // interior varies in length and offset from one row to the next.
            let vertical = exposed & 5 != 0;
            let stride = if vertical { side } else { 1 };
            let mut end = i;
            while cut[end] == (finish, exposed) {
                cut[end] = (0, 0);
                end += stride;
            }
            let cells = (end - i) / stride;
            let length = cells as f32 / 3.;
            let span = if finish == 1 {
                rng.range(0.485, 0.79)
            } else {
                rng.range(0.58, 0.82)
            };
            let count = (length / span).round().max(1.) as usize;
            let first = if vertical { z } else { x };
            // A change of exposure always ends a run at a turning point.
            // Only its two ends can move. The joints in between stay straight.
            let ends = |u| {
                if vertical {
                    [corner(x, u), corner(x + 1, u)]
                } else {
                    [corner(u, z), corner(u, z + 1)]
                }
            };
            let mut start = ends(first);
            for j in 1..=count {
                let next = if j == count {
                    ends(first + cells)
                } else {
                    let split = coord(first)
                        + (j as f32 + rng.range(-0.205, 0.205)) * length / count as f32;
                    if vertical {
                        [paving.at(coord(x), split), paving.at(coord(x + 1), split)]
                    } else {
                        [paving.at(split, coord(z)), paving.at(split, coord(z + 1))]
                    }
                };
                let row = if vertical {
                    [start[0], next[0], next[1], start[1]]
                } else {
                    [start[0], start[1], next[1], next[0]]
                };
                let tint = rng.range(-0.021, 0.021);
                paving.ashlar(m, row, shade + vec3(tint, 0., -tint), exposed, &mut rng);
                start = next;
            }
        }
    }
}

// End the last courses just outside the gate. Stagger their ends, then
// leave the transition to the dirt already worn into the ground below.
fn paved_approach(m: &mut Mesh, d: terrain::District) {
    let s = Square::district(d);
    let paving = Paving::new(d);
    let side = paving.right;
    let radius = [5., 4., 3.][d.kind] / 3.;
    let steps = if d.kind == 2 { 6 } else { 12 };
    let mut rng = Rng::new(world::key(
        world::active().seed,
        0x4150524e,
        d.kind as i32,
        0,
        0,
    ));
    let row = |k: usize| {
        let t = k as f32 / steps as f32;
        let mid = s.p.lerp(s.junction(), t);
        let width = radius + (1.05 - radius) * t;
        std::array::from_fn::<_, 5, _>(|i| {
            let point = mid + side * ((i as f32 - 2.) * width * 0.5);
            let h = if k == 0 {
                d.p.y
            } else {
                terrain::floor(point.x, point.z)
            };
            point.with_y(h + 0.033)
        })
    };
    let mut prev = row(0);
    for k in 1..=steps {
        let next = row(k);
        for j in 0..4 {
            let end = [3, 5, 6, 4][j].min(steps / 2 + 1);
            if k > end {
                continue;
            }
            let corners = [prev[j], next[j], next[j + 1], prev[j + 1]];
            if corners.iter().any(|p| p.y < 0.04)
                || (0..4).any(|j| (corners[j].y - corners[(j + 1) % 4].y).abs() > 0.39)
            {
                continue;
            }
            let mut exposed = if j == 0 {
                1
            } else if j == 3 {
                4
            } else {
                0
            };
            if k == end {
                exposed |= 2;
            }
            let tint = if d.kind == 1 {
                if j == 0 || j == 3 {
                    QUAY_BLUE
                } else {
                    QUAY_SAND
                }
            } else if exposed != 0 {
                vec3(0.324, 0.318, 0.299)
            } else {
                vec3(0.445, 0.395, 0.331)
            };
            paving.ashlar(m, corners, tint, exposed, &mut rng);
        }
        prev = next;
    }
}

#[cfg(test)]
#[test]
fn diagonal_kerbs_follow_the_lane_and_enclose_the_paving() {
    let d = terrain::District {
        p: Vec3::ZERO,
        rx: 19.,
        rz: 19.,
        turn: 0,
        kind: 2,
        island: 1,
    };
    for slope in [1., -1., 0.35, -0.15] {
        let blocks: Vec<_> = (-12..=12)
            .map(|i| {
                let x = i as f32 / 3.;
                let z = x * slope;
                [x - 1., z - 1., x + 1., z + 1.]
            })
            .collect();
        let mut original = Mesh::default();
        let mut eased = Mesh::default();
        pave_courses(&mut original, d, &blocks, false);
        pave_courses(&mut eased, d, &blocks, true);
        assert_eq!(original.idx.len(), eased.idx.len());
        assert_eq!(original.vtx.len(), eased.vtx.len());

        let mut area = 0f64;
        let mut boundary = 0f64;
        let mut checked = 0;
        for tri in eased.idx.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(eased.vtx[tri[i] as usize].p));
            let up = (b - a).cross(c - a).y;
            if c.y < 0. {
                // Each kerb skirt has one triangle with its top edge b -> a.
                assert_eq!(up, 0.);
                if b.y > 0. {
                    boundary += b.cross(a).y as f64;
                    if slope.abs() == 1. && a.x.abs() < 2. {
                        // The original edge jumps from five to six courses.
                        // The eased tips should stay within 6 cm of the inside line.
                        let offset = (a.z - slope * a.x).abs() - 5. / 3.;
                        assert!((-0.001..0.06).contains(&offset), "{a:?}");
                        checked += 1;
                    }
                }
            } else {
                assert!(up > 0., "{a:?} {b:?} {c:?}");
                area += up as f64;
            }
        }
        assert!((area - boundary).abs() < 0.001, "{area} {boundary}");
        if slope.abs() == 1. {
            assert!(checked >= 20);
        }
    }
}

#[cfg(test)]
#[test]
fn castle_approach_keeps_a_clear_kerb_beyond_sixty_metres() {
    let d = terrain::District {
        p: vec3(0., 5., 0.),
        rx: 40.,
        rz: 61.,
        turn: 3,
        kind: 0,
        island: 1,
    };
    let mut mesh = Mesh::default();
    pave_courses(
        &mut mesh,
        d,
        &[[-1.4, 54., 1.4, 60.1], [-1.4, -60.1, 1.4, -54.]],
        true,
    );
    for sign in [-1., 1.] {
        assert!(mesh.vtx.iter().any(|v| v.p[0] * sign > 59.8));
    }
}

#[test]
fn crossing_streets_and_compass_cover_the_square_only_once() {
    let blocks = [
        [-7., -7., 7., 7.],
        [-1., -10., 1., 10.],
        [-11., -1., 11., 1.],
    ];
    for turn in 0..4 {
        let mut mesh = Mesh::default();
        let d = terrain::District {
            p: vec3(-126.55, 3.76, 126.98),
            rx: 19.,
            rz: 19.,
            turn,
            kind: 1,
            island: 1,
        };
        pave_streets(&mut mesh, d, &blocks);
        let mut area = 0f64;
        for tri in mesh.idx.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(mesh.vtx[tri[i] as usize].p));
            let up = (b - a).cross(c - a).y;
            assert!(up >= 0.);
            if up > 0. {
                assert!(a.y.min(b.y).min(c.y) > d.p.y + 0.024);
            }
            area += up as f64 * 0.5;
        }
        // 14 m square, plus two 2 m wide streets extending 6 m and 8 m.
        assert!((area - 224.).abs() < 0.004, "{area}");
    }
}

fn roadway(m: &mut Mesh, a: Vec3, b: Vec3, kind: u8) {
    let f = flat(b - a).normalize_or(Vec3::Z);
    let side = Y.cross(f);
    let width = [0., 0.51, 1.05, 1.73][kind as usize];
    let horizontal = flat(b - a).length();
    if horizontal < 0.01 || (a.y - b.y).abs() > horizontal * 0.86 {
        return;
    }
    let n = (horizontal / 0.37).ceil().max(2.) as usize;
    let salt = a.x * 155.7 + a.z * 9.72;
    let paint = |i: usize, row: usize| {
        let t = i as f32 / n as f32;
        let sway = (salt + i as f32 * 0.57).sin();
        let edge = [-1., -0.72, -0.43, 0., 0.43, 0.72, 1.][row];
        let wear = if kind == 1 { 0.17 } else { 0.052 };
        let dx = (edge * (1. + wear * sway) + 0.04 * sway) * width;
        let p = a.lerp(b, t) + side * dx + f * (t - 0.5) * 0.06;
        let v = seat(p);
        // Leave a gap where the surface is missing. Never stretch a flat
        // ribbon across a cliff from the interpolated grid height.
        if v.y < 0.02 || (v.y - p.y).abs() > 0.34 + dx.abs() * 0.62 {
            return None;
        }
        Some(v + Y * (0.018 + 0.0085 * kind as f32 + 0.005 * sway))
    };
    let mut last = [None; 7];
    for j in 0..=n {
        let mut now = [None; 7];
        for r in 0..7 {
            now[r] = paint(j, r);
        }
        if j > 0 {
            for r in 0..6 {
                let [Some(a), Some(b), Some(c), Some(d)] =
                    [last[r], now[r], now[r + 1], last[r + 1]]
                else {
                    continue;
                };
                let row = [a, b, c, d];
                let t = (a + b + c + d) * 0.25;
                if (seat(t).y - t.y).abs() > 0.12
                    || [b - a, c - b, d - c, a - d]
                        .iter()
                        .any(|&e| e.y.abs() > 0.038 + 0.87 * flat(e).length())
                {
                    continue;
                }
                let noise = (salt + r as f32 * 11.15 + j as f32 * 3.98).sin();
                let tint = if kind == 1 && (r == 0 || r == 5) {
                    if noise > 0.36 {
                        continue;
                    }
                    vec3(0.296, 0.25, 0.147)
                } else if r == 0 || r == 5 {
                    vec3(0.33, 0.262, 0.122)
                } else if kind == 1 {
                    vec3(0.436, 0.325, 0.208) * if r == 2 || r == 3 { 1.04 } else { 0.94 }
                } else if kind == 2 {
                    vec3(0.45, 0.36, 0.27)
                } else {
                    vec3(0.56, 0.45, 0.34)
                };
                let col = tint.lerp(
                    vec3(0.67, 0.74, 0.79),
                    0.69 * ((t.y - 11.5) / 7.).clamp(0., 1.),
                ) * (1. + 0.13 * noise);
                panel(m, row, col * if kind == 1 { 0.85 } else { 0.72 }, 20.25);
                if kind > 1 {
                    let t = (row[0] + row[1] + row[2] + row[3]) * 0.25;
                    let inset = row.map(|v| v.lerp(t, 0.072) + Y * 0.012);
                    panel(m, inset, col, 20.25);
                }
            }
        }
        last = now;
    }
}
fn house(m: &mut Mesh, q: Plot) {
    let z = q.face;
    let x = Y.cross(z);
    let at = |u: f32, h: f32, v: f32| q.at(u, v) + Y * h;
    let trim = [
        vec3(0.27, 0.123, 0.054),
        vec3(0.15, 0.087, 0.024),
        vec3(0.076, 0.154, 0.263),
    ][q.role];
    let oak = [
        vec3(0.48, 0.246, 0.095),
        vec3(0.46, 0.25, 0.092),
        vec3(0.304, 0.395, 0.498),
    ][q.role];
    let stone = if q.role == 2 {
        vec3(0.476, 0.53, 0.618)
    } else {
        vec3(0.452, 0.383, 0.303)
    };
    let wash = [
        vec3(0.91, 0.739, 0.489),
        vec3(0.41, 0.225, 0.085),
        vec3(0.32, 0.385, 0.446),
    ][q.role];
    let roof = [
        vec3(0.415, 0.125, 0.067),
        vec3(0.147, 0.249, 0.115),
        vec3(0.121, 0.204, 0.308),
    ][q.role];
    let hue = 0.86 + 0.22 * ((q.stamp >> 4) % 16) as f32 / 15.;
    let roof = roof * hue;
    let eave = 3.26 + 0.23 * (q.stamp % 3) as f32;
    let rise = [1.13, 2.48, 0.80][q.role] + 0.18 * ((q.stamp >> 3) % 4) as f32;
    let top = eave + rise;
    let pitch = rise / 2.96;
    let cub = |m: &mut Mesh, u, h, v, w, y, d, col, mat| {
        plank(m, at(u, h, v), x * w, Y * y, z * d, col, mat)
    };
    let beam = |m: &mut Mesh, a: Vec3, b: Vec3, r: f32, w: f32, col: Vec3| {
        let along = (b - a) * 0.5;
        let cross = along.cross(z).normalize_or(Y);
        plank(m, (a + b) * 0.5, along, cross * r, z * w, col, 4.25);
    };
    // Short boards drape over the surface, keeping the original walking mesh.
    for i in 0..12 {
        for j in 0..10 {
            let u = (i as f32 - 6.) * 0.42;
            let v = (j as f32 - 5.) * 0.42;
            let p = |s, t| seat(q.at(u + s, v + t)) + Y * 0.052;
            let col =
                if q.role == 2 { stone } else { oak } * (0.81 + 0.16 * (i as f32 * 1.27).sin());
            panel(
                m,
                [p(0., 0.), p(0., 0.413), p(0.42, 0.413), p(0.42, 0.)],
                col,
                if q.role == 2 { 20.25 } else { 4.25 },
            );
        }
    }
    // Continuous raised lintel and flanking walls. Back wall uses the local
    // modular stone, timber or gothic fenestration piece.
    let upper = 2.67;
    cub(
        m,
        0.,
        (upper + eave) * 0.5,
        2.10,
        2.54,
        (eave - upper) * 0.5,
        0.12,
        wash,
        20.25,
    );
    model(
        m,
        floor_art(
            75 + [1, 0, 2][q.role],
            at(0., -0.64, -2.10),
            -z,
            5.08,
            eave + 0.70,
            0.37,
            0.,
        ),
        true,
        0.,
        false,
    );
    cub(m, 0., -0.39, -2.11, 2.56, 0.89, 0.18, stone, 20.25);
    for s in [-1., 1.] {
        cub(m, s * 1.76, 0.78, 2.1, 0.815, 1.98, 0.126, wash, 20.25);
        cub(m, s * 1.76, -0.39, 2.1, 0.83, 0.84, 0.17, stone, 20.25);
        cub(m, s * 2.51, -0.31, 0., 0.151, 0.91, 2.12, stone, 20.25);
        cub(m, s * 2.51, 0.9, 0., 0.112, 0.44, 2.11, wash, 20.25);
        cub(
            m,
            s * 2.51,
            (2.23 + eave) * 0.5,
            0.,
            0.112,
            (eave - 2.23) * 0.5,
            2.12,
            wash,
            20.25,
        );
        for hand in [-1., 1.] {
            cub(
                m,
                s * 2.51,
                1.76,
                hand * 1.44,
                0.118,
                0.57,
                0.69,
                wash,
                20.25,
            );
            cub(
                m,
                s * 2.48,
                eave * 0.5 - 0.42,
                hand * 2.09,
                0.134,
                eave * 0.5 + 0.66,
                0.14,
                trim,
                4.25,
            );
            cub(
                m,
                s * 2.48,
                1.77,
                hand * 0.775,
                0.147,
                0.57,
                0.054,
                trim,
                4.25,
            );
            cub(
                m,
                s * 2.51,
                eave - 0.16,
                hand * 1.01,
                0.16,
                0.11,
                1.16,
                trim,
                4.25,
            );
            cub(
                m,
                s * 2.51,
                1.77 + hand * 0.46,
                0.,
                0.18,
                0.063,
                0.84,
                trim,
                4.25,
            );
            beam(
                m,
                at(s * 0.96, 2.21, hand * 2.27),
                at(s * 2.44, 1.18, hand * 2.27),
                0.069,
                0.065,
                trim,
            );
        }
        cub(m, s * 2.51, 1.75, 0., 0.117, 0.54, 0.042, trim, 4.25);
        cub(m, s * 0.96, 0.98, 2.24, 0.103, 1.74, 0.16, trim, 4.25);
        cub(m, s * 1.76, 0.96, 2.25, 0.76, 0.065, 0.078, trim, 4.25);
        if q.role == 2 {
            // A staggered stone bond, projecting jambs and a stepped
            // parapet surrounding a lower slate roof on the watch house.
            for row in 0..13 {
                let h = -0.51 + row as f32 * 0.29;
                let split = if row % 2 == 0 { 1.76 } else { 1.47 };
                for (a, b) in [(1.04, split), (split, 2.59)] {
                    let k = 0.89 + 0.115 * (q.p.x + row as f32 * 1.7 + a * 3.7).sin();
                    cub(
                        m,
                        s * (a + b) * 0.5,
                        h,
                        2.296,
                        (b - a) * 0.5 - 0.013,
                        0.132,
                        0.073,
                        stone * k,
                        20.25,
                    );
                }
            }
            for i in 0..8 {
                cub(
                    m,
                    s * 1.02,
                    i as f32 * 0.365 - 0.055,
                    2.37,
                    0.144,
                    0.172,
                    0.127,
                    stone * 1.18,
                    20.25,
                );
            }
            let high = eave + 0.68;
            cub(
                m,
                s * 2.49,
                high * 0.5 - 0.44,
                2.12,
                0.39,
                high * 0.5 + 0.44,
                0.40,
                stone * 0.82,
                20.25,
            );
            for y in [0.53, high - 0.14] {
                cub(m, s * 2.49, y, 2.12, 0.49, 0.125, 0.49, stone * 1.18, 20.25);
            }
            for u in [-0.269, 0.269] {
                for v in [-0.269, 0.269] {
                    cub(
                        m,
                        s * 2.49 + u,
                        high + 0.17,
                        2.12 + v,
                        0.152,
                        0.207,
                        0.152,
                        stone,
                        20.25,
                    );
                }
            }
            cub(m, s * 1.73, 1.77, 2.409, 0.238, 0.65, 0.036, roof, 20.25);
            cub(
                m,
                s * 1.73,
                2.42,
                2.423,
                0.30,
                0.045,
                0.071,
                vec3(0.8, 0.52, 0.18),
                20.25,
            );
            cub(
                m,
                s * 1.73,
                1.69,
                2.456,
                0.075,
                0.269,
                0.018,
                vec3(0.93, 0.76, 0.37),
                20.25,
            );
        } else if q.role == 1 {
            for row in 0..14 {
                let h = -0.27 + row as f32 * 0.244;
                let k = 0.92 + 0.145 * (row as f32 * 2.72 + s * 4.6).sin();
                cub(m, s * 1.76, h, 2.219, 0.695, 0.115, 0.074, oak * k, 4.25);
            }
            // High green gables, carved struts and a leafy porch.
            beam(
                m,
                at(s * 0.96, 2.37, 2.38),
                at(s * 2.42, 1.28, 2.38),
                0.071,
                0.052,
                trim,
            );
            beam(
                m,
                at(s * 2.51, eave, 2.5),
                at(s * 0.66, eave + rise * 0.72, 2.5),
                0.125,
                0.095,
                roof,
            );
            for i in 0..4 {
                cub(
                    m,
                    s * (0.41 + i as f32 * 0.41),
                    eave - 0.21,
                    2.51,
                    0.058,
                    0.25 + i as f32 * 0.052,
                    0.083,
                    roof * 1.13,
                    4.25,
                );
            }
        }
        let f = 2.42 * s;
        for i in 0..8 {
            let k = (i as f32 + 0.5) / 8.;
            let span = 2.56 * (1. - k);
            cub(
                m,
                0.,
                eave + k * rise,
                s * 2.10,
                span,
                rise / 16. + 0.02,
                0.116,
                (if q.role == 1 { roof } else { oak }) * (1. - 0.17 * (i % 2) as f32),
                4.25,
            );
        }
        beam(m, at(0., top, f), at(2.99, eave, f), 0.135, 0.193, roof);
        beam(m, at(0., top, f), at(-2.99, eave, f), 0.135, 0.193, roof);
        cub(m, 0., eave - 0.07, s * 2.25, 2.72, 0.124, 0.116, trim, 4.25);
        cub(
            m,
            0.,
            eave + rise * 0.47,
            s * 2.31,
            0.115,
            rise * 0.48,
            0.073,
            trim,
            4.25,
        );
        // Stepped roof courses with offset butt joints and a rolled edge.
        for i in 0..10 {
            let t = (i as f32 + 0.5) * 0.303;
            let u = x * 0.171 - Y * (0.171 * pitch * s);
            let n = (Y + x * (s * pitch)).normalize() * 0.049;
            let p = at(s * t, top - t * pitch + 0.11, 0.);
            plank(m, p, u, n, z * 2.73, roof * 0.81, 20.25);
            for j in 0..8 {
                let h = 0.89 + 0.17 * ((j as f32 + i as f32 * 11.88 + q.p.x).sin());
                plank(
                    m,
                    p + z * ((j as f32 - 3.5) * 0.675) + n + Y * 0.014,
                    u,
                    n * 0.34,
                    z * 0.329,
                    roof * h,
                    20.25,
                );
            }
        }
    }
    cub(m, 0., top + 0.16, 0., 0.145, 0.123, 2.88, trim, 4.25);
    if q.role == 2 {
        cub(m, 0., 2.81, 2.43, 1.34, 0.173, 0.23, stone, 20.25);
        cub(m, 0., 3.03, 2.48, 1.51, 0.078, 0.28, roof, 20.25);
    } else if q.role == 1 {
        plank(
            m,
            at(0., 2.97, 2.6),
            x * 2.66,
            Y * 0.059 + z * 0.017,
            z * 0.56 - Y * 0.172,
            roof,
            20.25,
        );
        cub(m, 0., 2.77, 3.15, 2.712, 0.079, 0.082, trim, 4.25);
    }
    cub(m, 0., upper, 2.23, 1.25, 0.11, 0.204, oak, 4.25);
    cub(m, -1.23, 2.21, 2.49, 0.052, 0.054, 0.31, trim, 4.25);
    cub(m, -1.23, 2., 2.66, 0.024, 0.251, 0.026, trim, 4.25);
    cub(
        m,
        -1.23,
        1.79,
        2.66,
        0.126,
        0.163,
        0.117,
        vec3(2.6, 1.29, 0.24),
        110.,
    );
    for h in [1.61, 1.97] {
        cub(m, -1.23, h, 2.66, 0.15, 0.024, 0.15, trim, 4.25);
    }
    if q.stamp % 3 != 1 {
        cub(m, 1.27, top - 0.41, -0.99, 0.317, 0.96, 0.31, stone, 20.25);
        cub(m, 1.27, top + 0.55, -0.99, 0.38, 0.082, 0.37, trim, 20.25);
    }
}
