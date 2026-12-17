use super::*;
use glam::{vec2, vec3};

fn projection() -> Mat4 {
    Mat4::perspective_rh(64f32.to_radians(), 16. / 9., 0.043, 1100.)
}

#[test]
fn detached_decorations_do_not_invalidate_the_main_wall() {
    let mut p = Patch::default();
    wall(&mut p, -0.1, 0.1, -0.1, 0.1, -1.5);
    // A tessellated continuous sheet behind it shares every edge.
    let at = p.vertices.len() as u32;
    for row in 0..=12 {
        for col in 0..=12 {
            let v = p.vertices.len() as u32;
            p.vertices.push(vec3(col as f32 - 6., row as f32 - 6., -3.));
            if row > 0 && col > 0 {
                p.faces.extend([[v - 14, v - 13, v], [v - 14, v, v - 1]]);
            }
        }
    }
    assert_eq!(at, 4);
    p.keep_sheets();
    assert_eq!(p.vertices.len(), 169);
    assert_eq!(p.faces.len(), 288);
    p.link();
    let mask = p.project(projection());
    assert_eq!(mask.covered() as usize, W * H);
}

#[test]
#[ignore = "isolated timing run that activates a temporary world"]
fn profile_nearby_rock_visibility() {
    use crate::island::{atoll, caverns, Camera};
    use std::time::Instant;
    struct Restore(world::Spec);
    impl Drop for Restore {
        fn drop(&mut self) {
            world::activate(self.0);
        }
    }
    let _reset = Restore(world::active());
    let spec = world::Spec {
        seed: 693417,
        ..world::DEFAULT
    };
    world::activate(spec);
    let _ = terrain::height(0., 0.);
    let isle = atoll::islands(spec.seed)[0];
    for (name, base) in [
        ("meadow", atoll::view(Camera::new(), atoll::stop(0, 18))),
        (
            "reef",
            Camera {
                eye: vec3(-192., -20.89, 56.),
                ..Camera::new()
            },
        ),
        ("cave", caverns::view(Camera::new(), isle, 4)),
        ("grotto", caverns::view(Camera::new(), isle, 8)),
    ] {
        let build = Instant::now();
        let mut patch = Patch::nearby(base.eye, spec);
        let setup = build.elapsed().as_secs_f64() * 1000.;
        let mut visible = 0u64;
        let mut times = Vec::new();
        for k in 0..240 {
            let mut c = base;
            let t = k as f32 * 0.21;
            c.yaw += 0.89 * (t * 0.36).sin() + 0.19 * (t * 0.65).sin();
            c.pitch += 0.12 * (t * 0.51).sin();
            let vp = projection() * Mat4::look_to_rh(c.eye, c.dir(), Vec3::Y);
            let start = Instant::now();
            let mask = patch.project(vp);
            times.push(start.elapsed().as_secs_f64() * 1000.);
            visible += mask.covered() as u64;
        }
        times.sort_by(f64::total_cmp);
        eprintln!(
            "Coverage {name} faces={} setup={setup:.3}ms median={:.3}ms p95={:.3}ms masked={:.1}%",
            patch.faces.len(),
            times[120],
            times[228],
            100. * visible as f64 / (240 * W * H) as f64
        );
        if name == "cave" || name == "grotto" {
            assert!(visible > 0);
        }
    }
}
fn wall(p: &mut Patch, x0: f32, x1: f32, y0: f32, y1: f32, z: f32) {
    let n = p.vertices.len() as u32;
    p.vertices.extend([
        vec3(x0, y0, z),
        vec3(x1, y0, z),
        vec3(x1, y1, z),
        vec3(x0, y1, z),
    ]);
    p.faces.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
}

#[test]
fn visibility_cache_requires_same_rock_and_jittered_projection() {
    let mut p = Patch::default();
    wall(&mut p, -6., 6., -4., 4., -3.);
    p.link();
    let vp = projection();
    let original = p.project(vp);
    assert!(Arc::ptr_eq(&p.project(vp), &original));
    let jitter = Mat4::from_translation(vec3(0.001, 0., 0.)) * vp;
    let shifted = p.project(jitter);
    assert!(!Arc::ptr_eq(&original, &shifted));
    assert_eq!(original.vp, vp);
    assert_eq!(shifted.vp, jitter);
    drop(shifted);
    let reversed = p.project(vp * Mat4::from_rotation_y(std::f32::consts::PI));
    assert_eq!(reversed.covered(), 0);
    assert_eq!(original.covered() as usize, W * H);
    let mut other = Patch::default();
    other.link();
    assert_eq!(other.project(vp).covered(), 0);
}

#[test]
fn a_watertight_wall_can_hide_objects_beyond_its_diagonal() {
    let mut p = Patch::default();
    wall(&mut p, -6., 6., -4., 4., -3.);
    p.link();
    let m = p.project(projection());
    assert_eq!(m.covered() as usize, W * H);
    assert!(m.hidden(vec3(-5., -3., -70.), vec3(4., 5., -60.)));
    assert!(m.hidden(vec3(-3., -2., -60.), vec3(5., 2., -21.)));
    assert!(!m.hidden(vec3(-3., -2., -60.), vec3(5., 2., -7.01)));
    assert!(!m.hidden(Vec3::splat(-90.), Vec3::splat(90.)));
    let flipped = p.project(projection() * Mat4::from_rotation_y(std::f32::consts::PI));
    assert_eq!(flipped.covered(), 0);
}

#[test]
fn preserve_narrow_doors_and_partially_exposed_clusters() {
    for gap in [0.001, 0.14, 1.12] {
        let mut p = Patch::default();
        wall(&mut p, -6., -gap, -4., 4., -4.);
        wall(&mut p, gap, 6., -4., 4., -4.);
        p.link();
        let m = p.project(projection());
        assert!(!m.hidden(vec3(-3., -1., -61.), vec3(3., 1., -58.)));
        assert!(!m.hidden(vec3(-1., -1., -91.), vec3(62., 1., -80.)));
        assert!(m.hidden(vec3(34., -1., -61.), vec3(36., 1., -58.)));
    }
}

#[test]
fn tiny_and_horizontal_silhouettes_mark_their_cells_uncertain() {
    let mut grid = vec![Cell::default(); W * H];
    outline(&mut grid, vec2(1.1, 2.01), vec2(1.11, 2.01), 7);
    assert_eq!(grid[W * 2 + 1].boundary, 7);
    assert_eq!(grid[W + 1].boundary, 7);
    outline(&mut grid, vec2(9.55, 2.99999), vec2(9.61, 3.001), 6);
    assert_eq!(grid[W * 3 + 9].boundary, 6);
    assert_eq!(grid[W * 2 + 9].boundary, 6);
}

#[test]
fn clipping_or_distant_shells_never_create_a_mask() {
    for z in [-112., -0.019, 90.] {
        let mut p = Patch::default();
        wall(&mut p, -6., 6., -4., 4., z);
        p.link();
        assert_eq!(p.project(projection()).covered(), 0);
    }
}
