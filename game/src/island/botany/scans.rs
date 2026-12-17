//! Scanned Poly Haven assets for shaded hollows and cave margins.
//! Placement has a dedicated seed stream and uses the finished terrain.
//! Do not use these small decorative meshes as navigation colliders.
use super::*;
use crate::island::{caverns, karst, upland};

const FERN: &[u8] = include_bytes!("../../../assets/islands/fern_02.mesh");
const STONE: &[u8] = include_bytes!("../../../assets/islands/rock_moss_set_01.mesh");
struct Shape<'a> {
    vertices: &'a [u8],
    indices: &'a [u8],
}

fn parts(mut data: &[u8]) -> Vec<Shape<'_>> {
    let mut out = Vec::new();
    while !data.is_empty() {
        let nv = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
        let ni = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let (vertices, tail) = data[8..].split_at(nv * 32);
        let (indices, next) = tail.split_at(ni * 2);
        out.push(Shape { vertices, indices });
        data = next;
    }
    out
}
impl Shape<'_> {
    fn place(
        &self,
        m: &mut Mesh,
        origin: Vec3,
        normal: Vec3,
        size: f32,
        angle: f32,
        fern: bool,
        ink: Vec3,
    ) {
        let base = m.vtx.len() as u32;
        let up = if fern {
            normal.lerp(Y, 0.55).normalize()
        } else {
            normal
        };
        let side = (ray(angle).cross(up)).normalize();
        let forward = up.cross(side);
        let rotate = |v: Vec3| forward * v.x + up * v.y + side * v.z;
        for bytes in self.vertices.chunks_exact(32) {
            let v: [f32; 8] = std::array::from_fn(|i| {
                f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap())
            });
            let offset = vec3(v[0], v[1], v[2]);
            let pos = origin + rotate(offset) * size;
            let n = rotate(vec3(v[3], v[4], v[5])).normalize_or_zero();
            let weight = (offset.y * 1.9 + offset.length() * 0.25).clamp(0., 1.);
            let occlusion = if fern {
                0.72 + 0.28 * weight
            } else {
                (0.78 + offset.y * 0.42).clamp(0.42, 1.)
            };
            m.v(pos, n, ink, if fern { 100. } else { 101. }, occlusion);
            m.motion([v[6], v[7], angle, weight * size]);
        }
        m.idx.extend(
            self.indices
                .chunks_exact(2)
                .map(|b| base + u16::from_le_bytes([b[0], b[1]]) as u32),
        );
        if fern {
            m.plant_range(origin, base as usize);
        }
    }
}
pub(super) fn add(m: &mut Mesh, spec: world::Spec) {
    let ferns = parts(FERN);
    let stones = parts(STONE);
    for island in atoll::islands_for(spec.seed, spec.generator) {
        let mut clumps = 0;
        let mut rocks = 0;
        let start = m.vtx.len();
        for attempt in 0..226 {
            let mut rng = Rng::new(world::key(
                spec.seed,
                0x5048464e,
                island.id as i32,
                0,
                attempt,
            ));
            let cave = attempt < 64;
            let k = attempt as usize % 6;
            let sign = if rng.chance(0.5) { 1. } else { -1. };
            let q = if cave {
                let side = if k < 3 {
                    rng.range(1.52, 2.97)
                } else {
                    rng.range(2.26, 3.84)
                };
                caverns::spine(island, k, rng.range(-4.3, 4.3), side * sign)
            } else {
                let anchor = upland::anchor(island, if attempt % 3 == 0 { 5 } else { 0 });
                let p = anchor + ray(TAU * rng.f32()) * rng.range(1.75, 15.5);
                island.point(p.x, p.z, 0.)
            };
            let (p, n) = terrain::bed_contact(q.x, q.z);
            if n.y < 0.57 || p.y < 0.36 {
                continue;
            }
            let (u, v) = island.local(p);
            if cave {
                if terrain::soffit(p).is_none_or(|roof| roof - p.y < 1.36) {
                    continue;
                }
            } else {
                let s = upland::sample(island, u, v);
                if crate::island::garrison::sites::street(p) || s.trail > 0.51 || karst::reserved(island, u, v) || s.forest < 0.18 {
                    continue;
                }
            }
            if rocks < 20 && (attempt % 4 == 1 || rng.chance(0.11)) {
                let size = if cave {
                    rng.range(0.24, 0.55)
                } else {
                    rng.range(0.29, 0.63)
                };
                let tint = if cave { rgb(0xccceaa) } else { rgb(0xe3eecc) };
                stones[rng.below(stones.len())].place(
                    m,
                    p - n * 0.11 * size,
                    n,
                    size,
                    TAU * rng.f32(),
                    false,
                    tint,
                );
                rocks += 1;
            }
            if cave && k >= 3 && rng.chance(0.52) {
                continue;
            }
            let phase = rng.f32() * TAU;
            let scale = rng.range(0.54, 1.56);
            let color = if cave { rgb(0x9ace77) } else { rgb(0xb3eb7b) };
            for leaf in 0..rng.below(3) + 1 {
                let spot = p + ray(phase + leaf as f32 * GOLD) * scale * rng.range(0.2, 0.75);
                let (root, up) = terrain::bed_contact(spot.x, spot.z);
                if up.y < 0.54 || (root.y - p.y).abs() > 0.55 || root.y < 0.2
                    || (!cave && crate::island::garrison::sites::street(root)) {
                    continue;
                }
                let h = scale * if leaf == 0 { 1. } else { rng.range(0.4, 0.84) };
                let tint = color.lerp(Vec3::ONE, rng.range(0.15, 0.79)) * rng.range(0.93, 1.22);
                ferns[rng.below(ferns.len())].place(
                    m,
                    root - Y * 0.018,
                    up,
                    h,
                    TAU * rng.f32(),
                    true,
                    tint,
                );
                clumps += 1;
            }
            if m.vtx.len() - start > 235_000 {
                break;
            }
        }
        eprintln!(
            "Scanned understory island {} ferns {clumps} rocks {rocks} vertices {}",
            island.id,
            m.vtx.len() - start
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scanned_objects_preserve_normals_uvs_and_faces() {
        for (src, num) in [(FERN, 4), (STONE, 6)] {
            let parts = parts(src);
            assert_eq!(parts.len(), num);
            for shape in parts {
                let mut m = Mesh::default();
                shape.place(
                    &mut m,
                    Vec3::ZERO,
                    vec3(0.2, 0.9, 0.3).normalize(),
                    1.0,
                    0.93,
                    num == 4,
                    Vec3::ONE,
                );
                assert!(m.vtx.len() > 300 && m.idx.len() % 3 == 0);
                assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
                assert!(m.vtx.iter().all(|v| Vec3::from(v.p).is_finite()
                    && Vec3::from(v.n).is_normalized()
                    && v.motion.iter().all(|x| x.is_finite())));
            }
        }
    }
}
