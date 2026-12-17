//! Paint only the stock being added to a cached borough mesh. The same
//! recipe in the player's inventory retains its own grain and materials.
use super::*;

pub(super) struct Palette {
    timber: Vec3,
    stone: Vec3,
    roof: Vec3,
    covering: f32,
    paint: Vec3,
}

// Match the material families in weathering.wgsl. Each tradition uses one
// quarry and one roof covering, including the valleys, hips and ridge caps.
const SLATE: f32 = 36.;
const FINE_STONE: f32 = 36.25;
const COPPER: f32 = 38.;

const TOWNS: [Palette; 4] = [
    // Steep slate roofs, oak framing and warm limewash.
    Palette {
        timber: vec3(0.354, 0.230, 0.161),
        stone: vec3(0.701, 0.635, 0.536),
        roof: vec3(0.309, 0.359, 0.411),
        covering: SLATE,
        paint: vec3(0.503, 0.195, 0.151),
    },
    // Pale limestone arcades and fired clay.
    Palette {
        timber: vec3(0.433, 0.307, 0.209),
        stone: vec3(0.782, 0.736, 0.651),
        roof: vec3(0.597, 0.332, 0.238),
        covering: FINE_STONE,
        paint: vec3(0.119, 0.326, 0.419),
    },
    // Grey granite, dark joinery and verdigris.
    Palette {
        timber: vec3(0.309, 0.214, 0.180),
        stone: vec3(0.504, 0.527, 0.537),
        roof: vec3(0.242, 0.432, 0.393),
        covering: COPPER,
        paint: vec3(0.104, 0.325, 0.291),
    },
    // Russet timber, sandstone and dark brown pantiles.
    Palette {
        timber: vec3(0.451, 0.269, 0.162),
        stone: vec3(0.650, 0.512, 0.403),
        roof: vec3(0.401, 0.251, 0.192),
        covering: FINE_STONE,
        paint: vec3(0.276, 0.387, 0.269),
    },
];

pub(super) fn district(seed: u64, kind: usize) -> &'static Palette {
    &TOWNS[land::tradition(seed, kind)]
}

impl Palette {
    pub(super) fn apply(&self, vertices: &mut [Vertex], a: &Part, grade: f32) {
        let roof = matches!(a.k, 504..=512 | 514..=522);
        let deck = matches!(a.k, 494..=503);
        let hip = matches!(a.k, 509..=511 | 519..=521);
        let normal = a.site().side();
        let depth = |v: &Vertex| (Vec3::from(v.p) - a.p).dot(normal).abs();
        // A cut piece has one pigment. Work on whole pieces so a material
        // index never interpolates between two different shaders on a face.
        for stock in vertices.chunk_by_mut(|v, w| v.motion[0] == w.motion[0] && v.col == w.col) {
            let tag = stock[0].motion[0];
            let [r, g, b] = stock[0].col;
            // The thin inlays on the truss and sash are individual mitred
            // faces. Keep their light wood distinct from the roof boards.
            let inlay = tag == 34.
                && matches!(a.k, 446 | 504..=523)
                && stock.len() == 4
                && depth(&stock[0]) < 0.2
                && Vec3::from(stock[0].n).dot(normal).abs() > 0.999;
            let (colour, surface) = if inlay {
                (self.stone.lerp(self.timber, 0.16) * (0.34 + r), tag)
            } else if roof && (tag != 34. || g < 0.466 * r) {
                // Cedar and the hip boards use teak, the rafters use oak.
                // Remove their authored tint before retaining course variation.
                let value = match tag {
                    35.25 => r / 0.73,
                    36. => b / 0.413,
                    36.25 => r / 0.685,
                    38. => g / 0.541,
                    _ => r / 0.48,
                };
                // Hip panels span a broad sheet instead of one shingle.
                let contrast = if hip { 0.24 } else { 0.57 };
                (self.roof * (1. + contrast * (value - 1.)), self.covering)
            } else if tag == 36. || tag == 36.25 || tag == 39. {
                // Brick, basalt, marble and rubble have different native
                // values. Match their exposed faces and keep joints recessed.
                let value = if tag == 39. {
                    1.045
                } else if tag == 36.25 {
                    0.97 + (r - 0.685) * 0.53
                } else if b > r {
                    0.94 + (b - 0.30) * 0.44
                } else if r < 0.37 {
                    0.72
                } else {
                    0.99 + (r - 0.68) * 0.28
                };
                // Dressed sills, keystones and springers stand proud of the
                // wall. The star mosaic has its own coloured stone inlay.
                let dressed = match a.k {
                    450..=453 => stock.iter().any(|v| depth(v) > 0.166),
                    456..=460 | 462 | 463 => stock.iter().any(|v| depth(v) > 0.205),
                    furnish::LADDER => r > 0.72, // worn stone nosings
                    _ => false,
                };
                let dye = if dressed {
                    self.stone * 1.086
                } else if a.k == 503 && (b > r || tag == 36.25) {
                    if b > r {
                        self.roof
                    } else {
                        self.paint
                    }
                } else {
                    self.stone
                };
                (dye * value, FINE_STONE)
            } else if tag == 34. || tag == 35.25 {
                // Keep grain on washed boards and bare timber. A frame or
                // swinging leaf projects past the 93 mm infill on either face.
                let board = matches!(a.k, 424 | 426 | 428 | 430 | 434..=439 |
                    444..=446 | 448 | 470 | 534..=539)
                    && stock.iter().all(|v| depth(v) <= 0.095);
                let dye = if g > r || b > r || g < r * 0.32 {
                    self.paint
                } else if matches!(a.k, 513 | 523) && stock.iter().all(|v| depth(v) <= 0.042) {
                    self.stone * (0.56 + 0.46 * r)
                } else if board && r > 0.16 {
                    self.stone * (0.90 + 0.09 * r)
                } else if deck {
                    self.timber * (0.86 + 0.41 * r)
                } else {
                    self.timber * (0.55 + 1.14 * r)
                };
                (dye, tag)
            } else if tag == 35. && g < r * 0.5 {
                (self.paint, tag)
            } else {
                // Leave glass, ironwork, brass details and linen alone.
                continue;
            };
            for v in stock {
                if surface != tag {
                    v.motion = [surface, 0., 0., 0.];
                }
                // Splash darkens the first courses, never the upper floors.
                // Exposed bevels and tread noses wear lighter than the sides.
                let splash = if deck {
                    0.
                } else {
                    (1. - (v.p[1] - grade) / 0.53).clamp(0., 1.)
                };
                let wear = 1. + 0.046 * v.n[1].max(0.) - 0.137 * splash;
                v.col = (colour * wear).into();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted(k: usize, palette: &Palette) -> Mesh {
        let part = Part::new(k, 0., 2.66, 0., 0);
        let mut mesh = Mesh::default();
        joinery::draw(&mut mesh, part.site(), false);
        palette.apply(&mut mesh.vtx, &part, 0.);
        mesh
    }

    #[test]
    fn washed_boards_masonry_and_towers_share_the_local_wall_colour() {
        for palette in &TOWNS {
            for k in (434..=443)
                .chain(450..=453)
                .chain(464..=469)
                .chain(540..=543)
            {
                let m = painted(k, palette);
                // Compare exposed boards behind their frame or the outward
                // faces of stones standing clear of the recessed mortar.
                let infill = k <= 439;
                let face = |v: &&Vertex| {
                    let depth = if infill {
                        (0.042..0.097).contains(&v.p[2])
                    } else {
                        v.p[2] > 0.14
                    };
                    depth && v.n[2] > 0.99 && v.motion[0] < 37.
                };
                let mut count = 0;
                let mut sum = Vec3::ZERO;
                for v in m.vtx.iter().filter(face) {
                    if !infill {
                        assert_eq!(
                            v.motion[0],
                            FINE_STONE,
                            "material seam in {}",
                            furnish::spec(k).name
                        );
                    }
                    sum += Vec3::from(v.col);
                    count += 1;
                }
                assert!(count > 0, "no outer face for {k}");
                let delta = sum / count as f32 - palette.stone;
                // Open seams between planks contribute a little more shadow.
                let limit = if infill { 0.12 } else { 0.085 };
                assert!(
                    delta.abs().max_element() < limit,
                    "unexpected wall colour in {k}: {delta}"
                );
            }
        }
    }

    #[test]
    fn tiles_hips_and_lean_roofs_keep_one_covering_per_town() {
        for palette in &TOWNS {
            for k in (504..=512).chain(514..=522) {
                let m = painted(k, palette);
                let mut count = 0;
                for v in &m.vtx {
                    // The support timbers still have their grain.
                    if v.motion[0] == 34. {
                        continue;
                    }
                    assert_eq!(v.motion[0], palette.covering, "wrong roof on {k}");
                    let dye = Vec3::from(v.col).normalize();
                    assert!(dye.distance(palette.roof.normalize()) < 0.001);
                    count += 1;
                }
                assert!(count > 0, "missing covering on {k}");
            }
        }
        for seed in [405, 408, 693417, 507] {
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                let left = district(seed, a);
                let right = district(seed, b);
                assert_ne!(left.roof, right.roof);
                assert_ne!(left.timber, right.timber);
                assert_ne!(left.stone, right.stone);
            }
        }
    }

    #[test]
    fn finishes_leave_geometry_glass_hardware_and_wood_grain_intact() {
        for k in furnish::BUILD..furnish::LADDER {
            let part = Part::new(k, 3., -2., 25., (k % 4) as u8);
            let mut m = Mesh::default();
            joinery::draw(&mut m, part.site(), true);
            let before = m.vtx.clone();
            TOWNS[k % 4].apply(&mut m.vtx, &part, -2.);
            for (a, b) in before.iter().zip(&m.vtx) {
                assert_eq!((a.p, a.n, a.mat, a.aux), (b.p, b.n, b.mat, b.aux));
                if b.motion[0] == 34. {
                    assert_eq!(a.motion, b.motion);
                }
                if !(504..=522).contains(&k) && matches!(a.motion[0], 37. | 38.) {
                    assert_eq!((a.col, a.motion), (b.col, b.motion));
                }
                assert!(b.col.iter().all(|v| v.is_finite() && *v >= 0.));
            }
            for face in m.idx.chunks_exact(3) {
                let tag = |i: usize| m.vtx[face[i] as usize].motion[0];
                assert!(
                    tag(0) == tag(1) && tag(1) == tag(2),
                    "mixed material on {k}"
                );
            }
        }
    }
}
