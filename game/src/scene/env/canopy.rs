//! The kelp forest uses a shared moving stipe, pneumatocysts and individually
//! folded blades. Each holdfast follows the actual limestone beneath it.
use super::*;
use glam::vec3 as v;

const KELP: f32 = 13.;
const GOLDEN_ANGLE: f32 = 2.399963;
type Dye = [f32; 3];

fn radial(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}

// Only the exposed rock surfaces are needed. Index by square metre rather
// than testing every outcrop for every finger of the holdfast.
#[derive(Default)]
struct Substrate(HashMap<(i32, i32), Vec<[u32; 3]>>);
impl Substrate {
    fn new(m: &Mb) -> Self {
        let mut grid = Self::default();
        for t in m.idx.chunks_exact(3) {
            let first = m.verts[t[0] as usize];
            if first.col[3] != ROCK || first.pos[2] > -77. {
                continue;
            }
            let a = Vec3::from(first.pos);
            let b = Vec3::from(m.verts[t[1] as usize].pos);
            let c = Vec3::from(m.verts[t[2] as usize].pos);
            let lo = a.min(b).min(c).floor();
            let hi = a.max(b).max(c).floor();
            if lo.z < -147. || lo.x > 23. || hi.x < -21. {
                continue;
            }
            for x in lo.x as i32..=hi.x as i32 {
                for z in lo.z as i32..=hi.z as i32 {
                    grid.0.entry((x, z)).or_default().push([t[0], t[1], t[2]]);
                }
            }
        }
        grid
    }
    fn root(&self, m: &Mb, x: f32, z: f32) -> Vec3 {
        let mut h = kelp_height(x, z);
        if let Some(triangles) = self.0.get(&(x.floor() as i32, z.floor() as i32)) {
            for face in triangles {
                let [a, b, c] = face.map(|i| Vec3::from(m.verts[i as usize].pos));
                let (ab, ac) = (b - a, c - a);
                let det = ab.x * ac.z - ab.z * ac.x;
                if det.abs() < 0.000001 {
                    continue;
                }
                let u = ((x - a.x) * ac.z - (z - a.z) * ac.x) / det;
                let w = (ab.x * (z - a.z) - ab.z * (x - a.x)) / det;
                if u >= 0. && w >= 0. && u + w <= 1. {
                    h = h.max(a.y + u * ab.y + w * ac.y);
                }
            }
        }
        v(x, h, z)
    }
}

// The forest grows in pockets, with tall open corridors between them.
// Ease the tips back into their pocket before the current reaches its peak.
// Leave the same room as the animated water-volume sweep on each bank.
#[derive(Clone, Copy)]
struct Pocket {
    l: f32,
    r: f32,
    back: f32,
    front: f32,
}
impl Pocket {
    fn at(x: f32, z: f32) -> Self {
        let (l, r) = if x < -11.5 {
            (-23., -14.86)
        } else if x < 0. {
            (-8.97, if z < -94. && z > -111. { -8.22 } else { -3.42 })
        } else {
            (
                if x > 12. {
                    11.55
                } else if z < -94. && z > -111. {
                    6.56
                } else {
                    3.57
                },
                24.,
            )
        };
        let (back, front) = if x < -11.5 || x > 12. {
            (-143., -82.34)
        } else if x < 0. && z > -94. {
            // Keep a cross-current gap from Lantern Run into the clearing.
            (-92.92, -82.34)
        } else if x < 0. && z > -111. {
            (-110.72, -97.08)
        } else if z > -94. {
            (-94.7, -82.34)
        } else if z > -111. {
            (-110.72, -94.1)
        } else if z > -122. {
            (-121.74, -117.27)
        } else {
            (-143., -130.28)
        };
        Self { l, r, back, front }
    }
    fn fit(self, p: Vec3) -> Vec3 {
        fn roll(q: f32, lo: f32, hi: f32) -> f32 {
            let width = 0.54f32.min((hi - lo) * 0.29);
            if q < lo + width {
                lo + width * width / (2. * width + lo - q)
            } else if q > hi - width {
                hi - width * width / (2. * width + q - hi)
            } else {
                q
            }
        }
        v(
            roll(p.x, self.l, self.r),
            roll(p.y, -10., 6.84),
            roll(p.z, self.back, self.front),
        )
    }
}

#[derive(Clone, Copy)]
struct Current {
    phase: f32,
    speed: f32,
    strength: f32,
    y: f32,
}
impl Current {
    fn sway(self, pos: Vec3, tip: f32, edge: f32) -> [f32; 4] {
        let weight = self.strength * smoothstep(0., 9.7, pos.y - self.y);
        [
            (weight + tip * 0.135).min(0.57),
            self.phase,
            self.speed,
            edge,
        ]
    }
}

fn holdfast(m: &mut Mb, bed: &Substrate, rng: &mut Rng, p: Vec3, pocket: Pocket, large: bool) {
    let start = rng.range(0., TAU);
    let branches = if large { 16 } else { 9 };
    for j in 0..branches {
        let a = start + GOLDEN_ANGLE * j as f32;
        let reach = rng.range(0.32, 0.92);
        let width = rng.range(0.032, 0.071);
        let twist = rng.range(-1.3, 1.3);
        let mut path = [Vec3::ZERO; 8];
        let mut radius = [0.; 8];
        for i in 0..8 {
            let s = i as f32 / 7.;
            let q = if i == 0 {
                p
            } else {
                pocket.fit(p + radial(a + twist * (s - 1.) + 0.18 * (s * 9.).sin()) * (reach * s))
            };
            let h = bed.root(m, q.x, q.z).y.clamp(p.y - 0.89, p.y + 0.48);
            let arch = 0.15 * (s * 7. + a).sin() * s * (1. - s);
            let y = lerp(p.y + 0.21, h, s.sqrt()) + arch - 0.095 * s.powi(5);
            path[i] = v(q.x, y, q.z);
            radius[i] = width * (1. - 0.81 * s);
        }
        let ochre = mix3(hex(0x6e4324), hex(0x99823e), rng.f32());
        tube(
            m,
            &path,
            &radius,
            6,
            &|t| mix3(ochre, hex(0x423327), t),
            KELP,
            &|_| [0., 0., 0., 3.5],
            true,
        );
        if large && j % 2 == 0 {
            let q = pocket.fit(path[4] + radial(a + 1.2) * 0.23);
            let low = bed.root(m, q.x, q.z) - Vec3::Y * 0.04;
            if low.distance(q) < 0.51 {
                tube(
                    m,
                    &[path[3], q + Vec3::Y * 0.053, low],
                    &[0.025, 0.018, 0.012],
                    4,
                    &|_| ochre,
                    KELP,
                    &|_| [0., 0., 0., 3.5],
                    true,
                );
            }
        }
    }
}

// A spindle-shaped float. Its axis points toward the blade's basal neck.
// Keep the same motion field on the stem, both tips and the blade root.
fn vesicle(m: &mut Mb, current: Current, a: Vec3, b: Vec3, radius: f32, dye: Dye, sides: u32) {
    let axis = (b - a).normalize();
    let side = axis.any_orthonormal_vector();
    let up = axis.cross(side);
    let first = m.verts.len() as u32;
    for (row, (t, r)) in [
        (0., 0.18),
        (0.23, 0.78),
        (0.61, 1.),
        (0.89, 0.72),
        (1., 0.19),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..sides {
            let angle = j as f32 * TAU / sides as f32;
            let out = side * angle.cos() + up * angle.sin();
            let p = a.lerp(b, t) + out * (r * radius);
            let n = (out + axis * (t - 0.5) * 1.67).normalize();
            m.v(
                p,
                n,
                mul3(dye, 0.49 + 0.44 * r + 0.22 * t),
                KELP,
                current.sway(p, 0., 1.5),
            );
            if row > 0 {
                let k = first + (row as u32 - 1) * sides;
                let next = (j + 1) % sides;
                m.quad(k + j, k + next, k + next + sides, k + j + sides);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Detail {
    Close,
    Grove,
    Distant,
    Pendant,
}

#[derive(Clone, Copy)]
struct Frond {
    pocket: Pocket,
    current: Current,
    dye: Dye,
    detail: Detail,
}

impl Frond {
    fn leaf(self, m: &mut Mb, rng: &mut Rng, node: Vec3, angle: f32, maturity: f32) {
        let (rows, span, facets) = match self.detail {
            Detail::Close => (18, 7, 8),
            Detail::Grove => (14, 5, 6),
            Detail::Distant => (11, 5, 5),
            Detail::Pendant => (24, 7, 9),
        };
        let stream = radial(angle);
        let cross = stream.cross(Vec3::Y);
        let crown = smoothstep(4.1, 6.25, node.y);
        let dir = (stream + Vec3::Y * rng.range(-0.12, 0.83)).normalize();
        let neck = self.pocket.fit(node + dir * rng.range(0.063, 0.132));
        let base = self.pocket.fit(neck + dir * rng.range(0.117, 0.226));
        // A tightly curled tip can leave no room for a float.
        if base.distance_squared(neck) < 0.00009 || neck.distance_squared(node) < 0.00001 {
            return;
        }
        let gold = mix3(self.dye, hex(0xffc34b), rng.range(0.27, 0.68));
        tube(
            m,
            &[node, neck],
            &[0.021, 0.014],
            4,
            &|_| self.dye,
            KELP,
            &|s| self.current.sway(node.lerp(neck, s), 0., 2.5),
            true,
        );
        vesicle(
            m,
            self.current,
            neck,
            base,
            rng.range(0.032, 0.060),
            gold,
            facets,
        );
        let pendant = matches!(self.detail, Detail::Pendant);
        let (length, breadth, lift) = if pendant {
            (
                rng.range(1.46, 2.21),
                rng.range(0.187, 0.287),
                rng.range(-1.07, -0.62),
            )
        } else {
            (
                rng.range(0.89, 1.94) * (0.85 + 0.27 * maturity + 0.18 * crown),
                rng.range(0.098, 0.202) * (0.92 + 0.22 * maturity),
                rng.range(-0.25, 0.92) - crown * 0.52,
            )
        };
        let phase = rng.range(0., TAU);
        let curl = rng.sym() * 0.83;
        let bend = rng.range(0.16, 0.82);
        let twist = rng.range(-2.48, 2.48);
        let notch = rng.range(0.37, 0.87);
        let torn = if rng.chance(0.49) {
            rng.range(0.4, 0.94)
        } else {
            0.
        };
        let face_color = mix3(
            self.dye,
            hex(0xd8b238),
            rng.range(0.01, if pendant { 0.15 } else { 0.4 }),
        );
        let amber = mix3(face_color, hex(0xffda5e), 0.47);
        let start = m.verts.len() as u32;
        let curve = |u: f32| {
            let wave = phase + u * 7.;
            let rising = lift * u + bend * u * (1. - u) + 0.054 * u * wave.sin();
            let flowing = u * (0.84 + 0.13 * wave.cos()) - 0.12 * u.powi(3);
            let turn = curl * u * u * 0.56 + 0.07 * u * (u * 8.6 + phase).sin();
            base + length
                * (stream * flowing + Vec3::Y * rising + cross * turn + Vec3::X * (0.23 * u * u))
        };
        // Build the two crinkled laminae around a raised continuous vein.
        for i in 0..rows {
            let u = i as f32 / (rows - 1) as f32;
            let center = curve(u);
            let forward = (curve(u + 0.008) - curve(u - 0.008)).normalize_or_zero();
            let turn = phase * 0.58 + twist * u + 0.35 * (5.53 * u + phase).sin();
            let axis = (cross - forward * forward.dot(cross)).normalize_or_zero();
            let side = axis * turn.cos() + forward.cross(axis) * turn.sin();
            let normal = side.cross(forward);
            let taper =
                (0.053 + 0.947 * (u * TAU * 0.5).sin().max(0.).powf(0.64)) * (1.09 - 0.39 * u);
            for j in 0..span {
                let s = j as f32 / (span - 1) as f32;
                let lateral = 2. * s - 1.;
                let distance = lateral.abs();
                let margin = distance * distance;
                let ruffle = phase + u * 28.2 + lateral * 1.57;
                let bite = if lateral * curl > 0. {
                    torn * (1. - smoothstep(0., 0.113, (u - notch).abs()))
                } else {
                    0.
                };
                let width = breadth * taper * (1. + margin * 0.154 * ruffle.sin()) * (1. - bite);
                let fold =
                    0.18 * margin * ruffle.cos() + 0.24 * margin + 0.096 * (1. - distance).powi(6);
                let pos = self
                    .pocket
                    .fit(center + width * (side * lateral + normal * fold))
                    + (base - self.pocket.fit(base)) * (1. - smoothstep(0., 0.35, u));
                let vein = if j == span / 2 { 0.58 } else { 0. };
                let pigment = mix3(face_color, amber, vein + 0.36 * margin);
                let ribs = 0.079 * (u * 45. - distance * 3.21 + phase).cos();
                let tone = (0.54 + 0.46 * smoothstep(0., 0.26, u)) * (0.96 + ribs + 0.11 * margin);
                m.v(
                    pos,
                    normal,
                    mul3(pigment, tone),
                    KELP,
                    self.current.sway(pos, u * u, s),
                );
            }
        }
        // True two-sided normals include curvature at the torn edge.
        for i in 0..rows {
            for j in 0..span {
                let k = start + i * span + j;
                let p = |i: u32| Vec3::from(m.verts[i as usize].pos);
                let along = p(k + if i + 1 < rows { span } else { 0 })
                    - p(k - if i > 0 { span } else { 0 });
                let width =
                    p(k + if j + 1 < span { 1 } else { 0 }) - p(k - if j > 0 { 1 } else { 0 });
                let n = width.cross(along).try_normalize().unwrap_or(Vec3::Y);
                m.verts[k as usize].nrm = n.to_array();
                if i + 1 < rows && j + 1 < span {
                    // Some older blades have narrow open windows between veins.
                    if span == 7 && torn > 0.72 && j == 1 && i == 10 {
                        continue;
                    }
                    m.quad(k, k + 1, k + span + 1, k + span);
                }
            }
        }
    }
}

// Understory. Long, narrow surfgrass slips between the short red blades.
// Low red algae divide into forks repeatedly along a curled central strap.
fn understory(m: &mut Mb, bed: &Substrate, rng: &mut Rng, p: Vec3, pocket: Pocket) {
    let meadow = radial(rng.range(0., TAU));
    let lush = rng.range(0.63, 1.24);
    for i in 0..46 {
        let dir = radial(rng.range(0., TAU));
        let q = pocket.fit(p + meadow * 0.69 + dir * rng.range(0.14, 0.94));
        let root = bed.root(m, q.x, q.z) - Vec3::Y * 0.094;
        let phase = i as f32 * GOLDEN_ANGLE;
        let height = rng.range(0.29, 1.07) * lush;
        let lean = dir * rng.range(0.11, 0.78) + Vec3::X * 0.24;
        let path: [Vec3; 9] = std::array::from_fn(|j| {
            let t = j as f32 / 8.;
            pocket.fit(
                root + height
                    * (Vec3::Y * (t - 0.18 * t * t)
                        + lean * t * t
                        + meadow * (0.097 * t * (phase + t * 6.).sin())),
            )
        });
        let tint = mix3(hex(0x4f942b), hex(0xb7c749), rng.f32());
        let w = rng.range(0.041, 0.087);
        ribbon(
            m,
            &path,
            &|t| w * (1. - 0.96 * t.powi(3)),
            &|t| radial(phase + t * 1.84),
            &|t| mix3(hex(0x153a2c), tint, t),
            &|t| [0.12 * t * t * height, phase, 0.87, 0.],
        );
    }
    let q = pocket.fit(p - meadow * rng.range(0.42, 1.14));
    let base = bed.root(m, q.x, q.z) - Vec3::Y * 0.08;
    let dye = mix3(hex(0xb12828), hex(0xe04846), rng.f32());
    for k in 0..9 {
        let a = k as f32 * GOLDEN_ANGLE + q.x;
        let dir = radial(a);
        let lift = Vec3::Y * rng.range(0.29, 0.81) + dir * rng.range(0.11, 0.65);
        let path: [Vec3; 8] = std::array::from_fn(|j| {
            let t = j as f32 / 7.;
            pocket.fit(base + lift * t + dir * (0.054 * (t * 7.7 + a).sin() * t))
        });
        let motion = |p: Vec3| [0.095 * saturate(p.y - base.y), a, 0.87, 0.];
        tube(
            m,
            &path,
            &[0.032, 0.028, 0.023, 0.019, 0.016, 0.014, 0.012, 0.007],
            5,
            &|t| mix3(hex(0x62172f), dye, t),
            CORAL,
            &|t| motion(path[(7. * t).round() as usize]),
            true,
        );
        for j in 2..=6 {
            let side = radial(a + if j % 2 == 0 { 1.51 } else { -1.51 });
            let reach = rng.range(0.15, 0.34);
            let wing: [Vec3; 6] = std::array::from_fn(|i| {
                let t = i as f32 / 5.;
                if i == 0 {
                    path[j]
                } else {
                    pocket.fit(
                        path[j]
                            + reach * t * (lift + side * (1. - 0.52 * t) + Vec3::Y * (0.55 * t)),
                    )
                }
            });
            let start = m.verts.len();
            ribbon(
                m,
                &wing,
                &|t| 0.017 + 0.056 * (t * 3.1).sin(),
                &|t| radial(a + t * 0.91),
                &|t| mix3(dye, hex(0xff9947), t * t * 0.68),
                &|_| [0.; 4],
            );
            for w in &mut m.verts[start..] {
                w.col[3] = CORAL;
                w.sway = motion(Vec3::from(w.pos));
            }
        }
    }
}

fn colony(m: &mut Mb, bed: &Substrate, rng: &mut Rng, x: f32, z: f32, detail: Detail) {
    let pocket = Pocket::at(x, z);
    let mut p = bed.root(m, x, z);
    // Shelves that break the surface offer no room for a canopy. Follow
    // the lee of the cliff down to the nearest submerged anchoring point.
    if p.y > 1.3 {
        for i in 0..12 {
            let q = pocket.fit(p + radial(i as f32 * GOLDEN_ANGLE) * 1.62);
            let rock = bed.root(m, q.x, q.z);
            if rock.y < p.y {
                p = rock;
            }
            if p.y < 1.3 {
                break;
            }
        }
        if p.y > 4.5 {
            return;
        }
    }
    let (count, leaves, facets) = match detail {
        Detail::Close => (4, 22, 8),
        Detail::Grove => (3, 20, 7),
        Detail::Distant => (2, 16, 5),
        Detail::Pendant => (3, 18, 8),
    };
    let phase = rng.range(0., TAU);
    let plant = mix3(hex(0x647921), hex(0xc88a24), rng.f32());
    holdfast(m, bed, rng, p, pocket, count > 2);
    for stem in 0..count {
        let a = phase + stem as f32 * GOLDEN_ANGLE;
        let dir = radial(a);
        let side = dir.cross(Vec3::Y);
        let top = if stem == 0 || rng.chance(0.42) {
            rng.range(6.14, 6.77)
        } else {
            rng.range(2.3, 5.76)
        };
        let h = (top - p.y).max(1.15);
        let drift = Vec3::X * rng.range(0.08, 0.66) + dir * rng.range(0.49, 1.32);
        let curve = rng.range(0.22, 0.57);
        let reach = if top > 6. {
            rng.range(1.7, 3.44)
        } else {
            rng.range(0.39, 0.88)
        };
        let tide = Current {
            phase: phase + 0.14 * stem as f32,
            speed: rng.range(0.48, 0.69),
            strength: rng.range(0.31, 0.46),
            y: p.y,
        };
        let bough = Frond {
            pocket,
            current: tide,
            dye: mix3(plant, hex(0x597025), rng.range(0., 0.53)),
            detail,
        };
        let steps = 2 * leaves + 6;
        let thick = rng.range(0.038, 0.063);
        let mut path = Vec::with_capacity(steps + 1);
        let mut radius = Vec::with_capacity(steps + 1);
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let rise = 1. - (1. - t).powf(1.36);
            let waviness = (t * 9. + a).sin() * curve + (t * 18. + a).cos() * 0.117;
            let motion = side * waviness + dir * 0.26 * (t * 8.5 + a).sin();
            let trailing = (dir + Vec3::X * 0.71) * reach * t.powi(6);
            let q = p
                + Vec3::Y * (h * rise - 0.078)
                + motion * smoothstep(0., 0.54, t)
                + drift * rise.sqrt()
                + trailing;
            path.push(if j == 0 { q } else { pocket.fit(q) });
            radius.push(thick * (1. - 0.71 * t) * (1. + 0.091 * (t * 64. + phase).cos()));
        }
        tube(
            m,
            &path,
            &radius,
            facets,
            &|t| mix3(hex(0x493320), hex(0xb69a38), 0.17 + 0.76 * t),
            KELP,
            &|t| tide.sway(path[(steps as f32 * t).round() as usize], 0., 2.5),
            true,
        );
        for j in 0..leaves {
            let index = steps - 2 * j - rng.below(2);
            let swirl = a + 2.81 * j as f32 + 0.57 * (index as f32 * 0.56).sin() + rng.sym() * 0.57;
            bough.leaf(m, rng, path[index], swirl, 1. - index as f32 / steps as f32);
        }
    }
    if count > 2 {
        understory(m, bed, rng, p, pocket);
    }
}

// Where the shelf falls into the opening, two small stands lean over the
// deeper channel. Lower branches turn outward so the bell stays visible.
// Near the surface larger old blades hang from the curved crown.
fn overhang(m: &mut Mb, bed: &Substrate, rng: &mut Rng, side: f32) {
    let west = side < 0.;
    let pocket = Pocket {
        l: if west { -8.81 } else { 3.76 },
        r: if west { -3.98 } else { 9.35 },
        back: -105.8,
        front: -100.65,
    };
    let foot = if west {
        bed.root(m, -6.64, -102.78)
    } else {
        bed.root(m, 6.63, -103.01)
    };
    holdfast(m, bed, rng, foot, pocket, true);
    let phase = rng.range(0., TAU);
    for j in 0..3 {
        let strand = j as f32;
        let a = phase + strand * 1.63;
        let tide = Current {
            phase: phase + 0.08 * strand,
            speed: 0.49 + 0.035 * strand,
            strength: 0.326,
            y: foot.y,
        };
        let gold = if j == 0 {
            hex(0x425222)
        } else {
            mix3(hex(0x48511b), hex(0xad7720), 0.41 * strand)
        };
        let frond = Frond {
            pocket,
            current: tide,
            dye: gold,
            detail: Detail::Close,
        };
        let mut path = [Vec3::ZERO; 51];
        let mut radius = [0.; 51];
        let reach = if j == 0 {
            if west {
                2.11
            } else {
                2.56
            }
        } else {
            0.97 - strand * 0.65
        };
        for i in 0..51 {
            let t = i as f32 / 50.;
            let wave = 0.26 * (8.3 * t + a).sin() + 0.095 * (16.84 * t + a).sin();
            let over = smoothstep(0.57, 1., t);
            let bend = (wave + 0.47 * strand) * smoothstep(0., 0.58, t) - over * reach;
            let distance = 0.51 * (t * 6.1 + a).cos() * t + 0.72 * (strand - 0.68) * t;
            let tip = if j == 0 { 3.98 } else { 5.9 + 0.28 * strand };
            let y = lerp(foot.y - 0.08, tip, t)
                + if j == 0 {
                    over * 0.54 * (t * 7. + 1.5).sin()
                } else {
                    0.
                };
            path[i] = v(foot.x + side * bend, y, foot.z + distance);
            radius[i] = 0.069 - 0.047 * t + 0.0042 * (t * 42. + a).cos();
        }
        tube(
            m,
            &path,
            &radius,
            9,
            &|t| mix3(hex(0x3f2718), hex(0x8c7b25), t),
            KELP,
            &|t| tide.sway(path[(t * 50.).round() as usize], 0., 2.5),
            true,
        );
        for k in 0..22 {
            let i = 7 + k * 2;
            let hanging = j == 0 && i > 40;
            let angle = if hanging {
                (if west { 0. } else { TAU * 0.5 }) + rng.range(-1.14, 1.14)
            } else {
                a + k as f32 * 2.96 + rng.sym() * 0.42
            };
            let mut growth = frond;
            if hanging {
                growth.detail = Detail::Pendant;
                growth.dye = mix3(hex(0x273e21), hex(0x77561e), rng.range(0.14, 0.64));
            } else if path[i].y < 0.5 {
                // Keep the blade tips well away from the crab camera.
                if west {
                    growth.pocket.r = -5.81;
                } else {
                    growth.pocket.l = 6.11;
                }
            }
            growth.leaf(m, rng, path[i], angle, 0.88);
        }
    }
}

// Short, radially pleated red algae. Individual lobes have a narrow foot,
// a ruffled outer lip and irregular deep splits in the oldest margin.
fn rust_fan(m: &mut Mb, rng: &mut Rng, p: Vec3, h: f32, angle: f32) {
    let phase = rng.range(0., TAU);
    let old = mix3(hex(0x84243c), hex(0x9e301c), rng.f32());
    let young = mix3(hex(0xfc6343), hex(0xffaa59), rng.f32());
    for blade in 0..18 {
        let side = blade as f32 / 17. * 2. - 1.;
        let heading = angle + rng.sym() * 0.31;
        let spread = radial(heading);
        let depth = spread.cross(Vec3::Y);
        let lean = side * 0.97 + rng.sym() * 0.22;
        let reach = h * rng.range(0.56, 1.18) * (1. - 0.24 * side.abs());
        let bend = rng.sym() * 0.62;
        let phi = phase + blade as f32 * GOLDEN_ANGLE;
        let scale = rng.range(0.11, 0.24);
        for row in 0..15 {
            let t = row as f32 / 14.;
            let axis = spread * lean.sin() + Vec3::Y * lean.cos();
            let edge = spread * lean.cos() - Vec3::Y * lean.sin();
            for col in 0..9 {
                let s = col as f32 * 0.25 - 1.;
                let curl = 2.3 * phi + 2.5 * t + 10. * s;
                let cut = 1. - smoothstep(0., 0.29, (s - 0.22 * phi.cos()).abs());
                let lip = 0.056 * curl.sin() - 0.27 * cut + 0.044 * phi.cos();
                let along = t + lip * t.powi(4);
                let width = scale * (0.035 + along * along * 0.91 + 0.13 * (along * 4.).sin());
                let ridge = (s * 12. + phi + along * 1.7).cos();
                let u = depth
                    * (bend * along * along
                        + 0.13 * ridge * width
                        + 0.033 * (t * 9. + phi).sin() * t);
                let q = p + reach * (axis * along + edge * (width * s) + u);
                let n = (depth - edge * (0.53 * ridge) - axis * 1.44 * bend * along).normalize();
                let veins = 0.81 + 0.27 * ridge + 0.096 * (s * 23. - t * 3. + phi).cos();
                let dye = mix3(old, young, 0.24 * t + 0.76 * smoothstep(0.81, 1., t));
                let k = m.v(
                    q,
                    n,
                    mul3(dye, veins * (0.44 + 0.72 * t)),
                    CORAL,
                    [0.1 * h * t * t, phi, 0.82, 0.],
                );
                if row > 0 && col > 0 {
                    m.quad(k - 10, k - 9, k, k - 1);
                }
            }
        }
    }
}

// Tight clusters of pale, ribbed shells at the feet of the red stands.
// Each base is seated independently on the local slope.
fn shells(m: &mut Mb, bed: &Substrate, rng: &mut Rng, p: Vec3) {
    for j in 0..23 {
        let axis = radial(j as f32 * GOLDEN_ANGLE);
        let delta = axis * (j as f32).sqrt() * 0.137;
        let root = bed.root(m, p.x + delta.x, p.z + delta.z);
        let r = rng.range(0.049, 0.145);
        let h = r * rng.range(0.86, 1.77);
        let tint = mix3(hex(0xe1a575), hex(0xffedbe), rng.f32());
        let first = m.verts.len() as u32;
        for (row, (y, w, gain)) in [
            (-0.51, 1., 0.27),
            (0.06, 0.92, 0.56),
            (0.74, 0.68, 0.88),
            (1., 0.59, 1.23),
            (1.02, 0.36, 0.9),
            (0.54, 0.14, 0.1),
            (0.46, 0., 0.08),
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..12 {
                let a = TAU * i as f32 / 12.;
                let side = radial(a);
                let plate = if i % 2 == 0 { 1. } else { 0.84 };
                let slope = 0.11 * (a * 3. + p.z).cos() * y;
                let pos = root
                    + Vec3::Y * ((y + slope) * h)
                    + side * (plate * r * w)
                    + axis * 0.22 * y * h;
                let n = if row > 3 {
                    Vec3::Y - side * 0.48
                } else {
                    side + Vec3::Y * 0.57
                };
                m.v(pos, n.normalize(), mul3(tint, gain * plate), CORAL, [0.; 4]);
                if row > 0 {
                    let k = first + (row as u32 - 1) * 12;
                    let u = (i + 1) % 12;
                    if row == 6 {
                        m.tri(k + i, k + 12, k + u);
                    } else {
                        m.quad(k + i, k + i + 12, k + u + 12, k + u);
                    }
                }
            }
        }
    }
}

fn margins(m: &mut Mb, bed: &Substrate, seed: u64) {
    let mut rng = Rng::new(seed ^ 0xe27851);
    for side in [-1., 1.] {
        overhang(m, bed, &mut rng, side);
    }
    for (x, z, h, a) in [
        (-5.88, -103.52, 1.52, -0.78),
        (-6.74, -104.31, 1.24, -0.91),
        (-6.75, -107.53, 1.16, -0.3),
        (-7.65, -109.74, 1.29, -0.57),
        (6.29, -104.23, 1.54, 0.78),
        (5.66, -105.17, 0.89, 0.48),
        (6.08, -107.33, 1.36, 0.55),
        (6.88, -109.8, 1.71, 0.86),
    ] {
        let p = bed.root(m, x, z);
        rust_fan(m, &mut rng, p - Vec3::Y * 0.105, h, a);
        let base = p + v(-0.37 * x.signum(), 0., 0.41);
        shells(m, bed, &mut rng, base);
        let mut pocket = Pocket::at(x, z);
        if x < 0. {
            pocket.r = -5.3;
        } else {
            pocket.l = 5.79;
        }
        understory(m, bed, &mut rng, p, pocket);
    }
}

pub(super) fn build(m: &mut Mb, seed: u64) {
    let start = m.verts.len();
    let bed = Substrate::new(m);
    let mut rng = Rng::new(seed ^ 0x4136_8b21);
    // Unequal groves make breaks for the arch, the bell and the stern.
    // The central swim lane stays open all the way to the last clearing.
    let foreground = [
        (-15.46, -86.94),
        (-7.08, -87.36),
        (6.74, -89.15),
        (-8.33, -92.46),
        (10.91, -94.98),
        (-15.77, -96.47),
        (-8.51, -97.62),
        (7.92, -97.39),
        (15.53, -99.71),
        (-8.54, -102.08),
        (9.23, -101.32),
        (-15.67, -102.94),
        (7.34, -105.66),
        (-8.55, -107.93),
        (9.58, -109.18),
        (13.46, -112.71),
        (-15.93, -115.74),
        (-6.04, -119.62),
        (8.25, -119.71),
        (13.27, -123.1),
        (-15.66, -125.14),
        (15.41, -129.27),
        (-7.46, -131.94),
        (5.76, -132.65),
        (-15.63, -133.52),
    ];
    let middle = [
        (-8.16, -84.08),
        (12.51, -84.76),
        (-15.38, -90.13),
        (16.15, -90.81),
        (4.82, -92.16),
        (-5.71, -91.95),
        (13.74, -95.22),
        (-8.62, -99.78),
        (-16.39, -98.11),
        (12.56, -99.27),
        (15.34, -103.83),
        (-8.58, -104.3),
        (10.88, -104.6),
        (-16.23, -109.95),
        (13.21, -108.72),
        (16.75, -112.44),
        (-15.73, -112.69),
        (14.27, -115.33),
        (16.71, -117.81),
        (5.73, -119.1),
        (-8.01, -120.16),
        (-16.35, -120.76),
        (12.25, -120.13),
        (16.34, -123.4),
        (13.62, -126.89),
        (-15.92, -129.18),
        (11.75, -132.37),
        (16.12, -131.8),
        (-5.8, -134.62),
        (8.93, -134.1),
    ];
    for (x, z) in foreground {
        colony(m, &bed, &mut rng, x, z, Detail::Close);
    }
    for (x, z) in middle {
        colony(m, &bed, &mut rng, x, z, Detail::Grove);
    }
    for side in [-1., 1.] {
        for i in 0..14 {
            let x = side * rng.range(17.1, 19.75) + 0.74;
            let z = -88.5 - i as f32 * 3.61 + rng.sym() * 1.41;
            colony(m, &bed, &mut rng, x, z, Detail::Distant);
        }
    }
    for x in [-15.42, -8.63, -6.2, -4.86, 5.1, 7.44, 12.8, 15.45] {
        let z = rng.range(-136.8, -134.5);
        colony(m, &bed, &mut rng, x, z, Detail::Distant);
    }
    margins(m, &bed, seed);
    debug_assert!(m.verts.len() - start < 1_100_000);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_keeps_its_swim_lanes_at_maximum_sway() {
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        eprintln!("Forest: {} vertices", m.verts.len());
        assert!((750_000..1_100_000).contains(&m.verts.len()));
        assert!(m.idx.iter().all(|&i| (i as usize) < m.verts.len()));
        for vert in &m.verts {
            let p = Vec3::from(vert.pos);
            assert!(p.is_finite() && Vec3::from(vert.nrm).is_normalized());
            let w = vert.sway[0];
            assert!((0.0..=0.57).contains(&w));
            let lo = p.x - 0.68 * w;
            let hi = p.x + 2.08 * w;
            assert!(hi < -13.5 || lo > -9.5, "west lane {p:?}");
            assert!(hi < -2. || lo > 3., "central lane {p:?}");
        }
    }
}
