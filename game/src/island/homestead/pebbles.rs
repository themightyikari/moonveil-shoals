//! Six original shore stones from stones.py, with a close and distant mesh.
use super::*;
const DATA: &[u8] = include_bytes!("pebbles.bin");
const FORMS: usize = 6;
const STONE: f32 = 111.;

pub(super) fn stone(m: &mut Mesh, root: Vec3, r: f32, key: u64, hot: bool, near: bool) {
    let mut g = Rng::new(key);
    // Alternate the relaxed base silhouette with its subdivided close mesh.
    let i = (key % FORMS as u64) as usize * 8 + usize::from(near) * 4;
    let off = u32::from_le_bytes(DATA[i..i + 4].try_into().unwrap()) as usize;
    let model = &DATA[off..];
    let nv = u16::from_le_bytes([model[0], model[1]]) as usize;
    let ni = u16::from_le_bytes([model[2], model[3]]) as usize;
    let tint = [
        vec3(0.41, 0.40, 0.42),
        vec3(0.50, 0.43, 0.37),
        vec3(0.36, 0.355, 0.34),
        vec3(0.46, 0.425, 0.40),
    ][g.below(4) as usize]
        * g.range(0.88, 1.15);
    let rotate = glam::Mat3::from_rotation_y(g.f32() * std::f32::consts::TAU);
    let scale = vec3(
        g.range(0.91, 1.11),
        g.range(0.81, 1.17),
        g.range(0.85, 1.15),
    );
    let first = m.vtx.len() as u32;
    let point = |b: &[u8]| {
        Vec3::from_array(std::array::from_fn(|i| {
            f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap())
        }))
    };
    for rec in model[4..4 + nv * 24].chunks_exact(24) {
        let local = point(rec);
        let p = root + (Vec3::Y * 0.28 + rotate * (scale * local)) * r;
        let normal = (rotate * (point(&rec[12..]) / scale)).normalize_or_zero();
        let ao = (0.80 + local.y * 0.46).clamp(0.45, 1.);
        m.v(p, normal, tint, STONE, ao);
        m.motion([local.x, local.y, local.z + if hot { 4. } else { 0. }, 0.]);
    }
    let start = 4 + nv * 24;
    m.idx.extend(
        model[start..start + 2 * ni]
            .chunks_exact(2)
            .map(|v| first + u32::from(u16::from_le_bytes([v[0], v[1]]))),
    );
}

// Aim an inspection camera at real collected-world candidates. Rendering
// and highlights still go through Home::draw and its ordinary focus logic.
pub(in crate::island) fn stone_review(home: &mut Home, base: Camera) -> Result<Camera, String> {
    for origin in std::iter::once(base.eye).chain(littoral::stops().into_iter().map(|(_, p)| p)) {
        home.refresh(origin);
        let mut candidates = home.loose.clone();
        candidates.sort_by(|a, b| b.2.total_cmp(&a.2));
        for (_, p, r) in candidates {
            let center = p + Vec3::Y * (r * 0.33);
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.;
                let eye = center + vec3(a.sin(), 0.63, a.cos()) * 0.88;
                if !terrain::safe(eye) || !clearance::swimmable(eye, 0.18) {
                    continue;
                }
                if !(1..8).all(|t| terrain::sphere_clear(eye.lerp(center, t as f32 / 8.), 0.03)) {
                    continue;
                }
                let mut c = base;
                c.eye = eye;
                c.float = false;
                c.motion = Default::default();
                c.motion.foot = true;
                c.yaw = (-a.sin()).atan2(a.cos());
                c.pitch = -0.63_f32.atan();
                c.fov = 47.;
                home.refresh(eye);
                if home.stone_near(c).is_some_and(|(_, q)| q == p) {
                    eprintln!(
                        "STONE PASS seed {} pickup {:?} radius {:.3}",
                        world::active().seed,
                        p,
                        r
                    );
                    return Ok(c);
                }
            }
        }
    }
    Err("No accessible pickup near shore".into())
}
#[test]
fn focus_is_an_inlay_on_the_same_six_solid_stones() {
    for id in 0..FORMS {
        let mut cold = Mesh::default();
        let mut hot = Mesh::default();
        stone(&mut cold, Vec3::ZERO, 0.2, id as u64, false, true);
        stone(&mut hot, Vec3::ZERO, 0.2, id as u64, true, true);
        let mut far = Mesh::default();
        stone(&mut far, Vec3::ZERO, 0.2, id as u64, false, false);
        assert_eq!(cold.idx.len(), far.idx.len() * 4);
        assert!(far.idx.iter().all(|&i| (i as usize) < far.vtx.len()));
        assert_eq!(cold.idx, hot.idx);
        assert!(cold.idx.len() > 300);
        assert!(cold.idx.iter().all(|&i| (i as usize) < cold.vtx.len()));
        for (v, w) in cold.vtx.iter().zip(&hot.vtx) {
            assert_eq!(v.p, w.p);
            assert_eq!(v.n, w.n);
            assert_eq!((v.mat, w.mat), (STONE, STONE));
            assert!((0.45..=1.).contains(&v.aux));
            assert!(Vec3::from(w.n).is_normalized());
            assert!((w.motion[2] - v.motion[2] - 4.).abs() < 1e-6);
        }
    }
}
