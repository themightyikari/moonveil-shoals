use super::*;
fn render(k: usize, detail: bool, count: u32, t: f32) -> Mesh {
    let mut m = Mesh::default();
    draw(&mut m, k, O, 0, t, detail, count);
    m
}
#[test]
fn bounds_cover_both_meshes_and_stocked_contents() {
    for (k, name) in NAMES.iter().enumerate() {
        let mut low = 0;
        for high in [false, true] {
            let m = render(k, high, 12, 1.38);
            assert_eq!(m.idx.len() % 3, 0);
            assert!(m.vtx.len() > low, "{name} has no LOD change");
            low = m.vtx.len();
            for vertex in &m.vtx {
                let p = Vec3::from(vertex.p);
                assert!(
                    Vec3::from(vertex.n).is_normalized(),
                    "{name} invalid normal"
                );
                assert!(
                    p.is_finite() && p.with_y(0.).length() <= radius(k),
                    "{name} bounds at {p:?}"
                );
                assert!(vertex
                    .col
                    .iter()
                    .chain(&vertex.motion)
                    .all(|x| x.is_finite()));
            }
            for tri in m.idx.chunks_exact(3) {
                let p = |i: usize| Vec3::from(m.vtx[tri[i] as usize].p);
                assert!(
                    (p(1) - p(0)).cross(p(2) - p(0)).length_squared() > 1e-17,
                    "{name} collapsed triangle {tri:?}"
                )
            }
        }
    }
}
#[test]
fn placements_append_with_quarter_turns_and_leave_previous_meshes_in_place() {
    let mut m = render(0, false, 1, 0.);
    let first = m.vtx.len();
    let initial = m.idx.len();
    let q = v(-12., 4., 19.);
    let source = render(7, true, 0, 0.);
    draw(&mut m, 7, q, 1, 0., true, 0);
    assert!(m.idx[initial..].iter().all(|&ix| ix as usize >= first));
    for (a, b) in source.vtx.iter().zip(&m.vtx[first..]) {
        let [x, y, z] = a.p;
        assert_eq!(Vec3::from(b.p), q + v(z, y, -x));
    }
}
#[test]
fn food_storage_and_lights_are_live() {
    for k in 0..19 {
        if k == 13 {
            continue;
        }
        let empty = render(k, true, 0, 0.);
        let used = render(k, true, 1, 0.);
        assert!(
            used.idx.len() > empty.idx.len(),
            "{} has no visible contents",
            NAMES[k]
        );
    }
    let cold = render(11, true, 2, 0.);
    let hot = render(11, true, 2, 1.);
    assert!(cold.vtx.iter().zip(&hot.vtx).any(|(a, b)| a.p != b.p));
    for k in 30..38 {
        let m = render(k, true, 0, 0.);
        assert!(
            m.vtx
                .iter()
                .any(|x| x.mat == GLOW && (x.p[1] - lamp(k)).abs() < 0.091),
            "{} has no visible flame",
            NAMES[k]
        );
    }
}
