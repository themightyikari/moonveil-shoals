use super::*;

#[test]
fn models_have_indexed_finite_geometry_and_respect_their_build_envelope() {
    // The saw, grilles and lantern struts all overlap their frames slightly.
    // Test a translated origin as well, to catch thin triangles lost to precision.
    for (p, side) in [(O, Z), (vec3(-702.12, -24.54, 146.0), X)] {
        for k in 205..=253 {
            let mut m = Mesh::default();
            draw(&mut m, k, p, side, false);
            assert!(
                !m.idx.is_empty() && m.idx.len() % 3 == 0,
                "{k} is missing faces"
            );
            let dims = size(k);
            for v in &m.vtx {
                let q = Vec3::from(v.p) - p;
                let local = vec3(q.dot(Y.cross(side)), q.y, q.dot(side));
                assert!(local.is_finite() && Vec3::from(v.n).is_normalized(), "{k}");
                assert!(
                    local.y >= -0.012 && (local.abs() - dims).max_element() < 0.012,
                    "{k}: {local:?}"
                );
            }
            for tri in m.idx.chunks_exact(3) {
                let [a, b, c] = [0usize, 1, 2].map(|i| Vec3::from(m.vtx[tri[i] as usize].p));
                assert!(
                    (b - a).cross(c - a).length_squared() > 1e-15,
                    "{k} has a collapsed face"
                );
            }
        }
    }
}

#[test]
fn stairs_rise_towards_positive_local_z() {
    for (kind, count) in [(249, 16), (252, 10)] {
        let mut m = Mesh::default();
        draw(&mut m, kind, O, Z, false);
        let e = size(kind);
        let dz = 2. * e.z / count as f32;
        for j in 0..count {
            let middle = (j as f32 + 0.5) * dz - e.z;
            let height = (j as f32 + 1.) * e.y / count as f32;
            // Sample a vertical ray through each step, away from mortar seams.
            let q = vec3(0.129, 0., middle);
            let top = m
                .idx
                .chunks_exact(3)
                .filter_map(|tri| {
                    let [a, b, c] = [0usize, 1, 2].map(|i| Vec3::from(m.vtx[tri[i] as usize].p));
                    let area = (b - a).cross(c - a).y;
                    if area.abs() < 1e-7 {
                        return None;
                    }
                    let u = (b - q).cross(c - q).y / area;
                    let v = (c - q).cross(a - q).y / area;
                    let w = 1. - u - v;
                    (u.min(v).min(w) >= -0.0001).then_some(a.y * u + b.y * v + c.y * w)
                })
                .reduce(f32::max)
                .expect("missing tread");
            assert!(
                (top - height).abs() < 0.004,
                "tread {kind}/{j}: {top} vs {height}"
            )
        }
    }
}

#[test]
fn counterweights_retract_and_lantern_switches_off() {
    for open in [false, true] {
        let mut door = Mesh::default();
        draw(&mut door, 240, O, Z, open);
        let aperture = door.vtx.iter().any(|v| v.p[0].abs() < 1. && v.p[1] < 2.30);
        assert_eq!(aperture, !open);
        let mut glow = Mesh::default();
        draw(&mut glow, 245, O, Z, open);
        assert_eq!(glow.vtx.iter().any(|v| v.mat == BULB), !open);
        let mut supports = Mesh::default();
        pile(&mut supports, Y * 0.91, O);
        assert!(supports.vtx.iter().any(|v| (v.p[1] - 0.91).abs() < 0.001));
    }
}
