use super::*;
use std::collections::HashSet;

fn build(k: usize, r: u8, open: bool) -> Mesh {
    let mut m = Mesh::default();
    draw(&mut m, Site { k, p: O, rot: r }, open);
    m
}
#[test]
fn pier_stays_inside_footprint_and_ladder_matches_walk_heights() {
    let p = vec3(22., 8., -3.);
    for h in [0.4, 0.58, 0.9, 2.1, 3.2] {
        let mut m = Mesh::default();
        pier_base(&mut m, p, h);
        let mut bottom = 0f32;
        let mut top = -h;
        for v in &m.vtx {
            let q = Vec3::from(v.p) - p;
            assert!(q.x.abs() <= 0.3301 && q.z.abs() <= 0.3301);
            bottom = bottom.min(q.y);
            top = top.max(q.y);
        }
        assert!(top.abs() < 0.0001 && (bottom + h).abs() < 0.0001);
    }
    for rot in 0..4 {
        let mut m = Mesh::default();
        let s = Site { p, k: FIRST, rot };
        gallery_ladder(&mut m, s);
        let mut spans = [0f32; 16];
        let mut base = 0f32;
        for v in &m.vtx {
            let q = Vec3::from(v.p) - p;
            assert!(q.y <= 2.6601 && q.dot(s.right()).abs() <= 0.5101);
            base = base.min(q.y);
            for (j, span) in spans.iter_mut().enumerate() {
                if (q.y - (j + 1) as f32 * (2.66 / 16.)).abs() < 0.0001
                    && (q.dot(s.side()) - (1.2 - j as f32 * 0.16)).abs() <= 0.081
                {
                    *span = span.max(q.dot(s.right()).abs())
                }
            }
        }
        assert!(base <= -1.3 && spans.iter().all(|w| (*w - 0.51).abs() < 0.0001));
    }
}
#[test]
fn every_plan_is_buildable_and_generates_finite_triangles() {
    let mut seen = HashSet::new();
    assert_eq!(TABS.len() * 10, PLANS.len());
    for k in FIRST..FIRST + PLANS.len() {
        let a = spec(k);
        assert!(seen.insert(a.name));
        assert!(a.cost.iter().sum::<u32>() > 0 && a.dims.min_element() > 0.);
        for rot in 0..4 {
            let m = build(k, rot, false);
            assert!(!m.idx.is_empty() && m.idx.len() % 3 == 0);
            for v in &m.vtx {
                let p = Vec3::from(v.p);
                let sz = if rot % 2 == 0 {
                    a.dims
                } else {
                    vec3(a.dims.z, a.dims.y, a.dims.x)
                };
                assert!(
                    p.is_finite() && p.abs().cmple(sz + Vec3::splat(0.005)).all() && p.y >= -0.004,
                    "{} {:?} exceeds {:?}",
                    a.name,
                    p,
                    sz
                );
                assert!((Vec3::from(v.n).length() - 1.).abs() < 0.001);
                assert!(v.motion.iter().all(|s| s.is_finite()));
            }
            for tri in m.idx.chunks_exact(3) {
                let p = |j: usize| Vec3::from(m.vtx[tri[j] as usize].p);
                let face = (p(1) - p(0)).cross(p(2) - p(0));
                assert!(face.length_squared() > 1e-15, "{} invalid face", a.name);
                let normal = Vec3::from(m.vtx[tri[0] as usize].n);
                assert!(normal.dot(face) > 0., "{} inverted normal", a.name)
            }
        }
    }
}
#[test]
fn open_doors_and_archways_leave_the_promised_centre_clear() {
    for k in FIRST..FIRST + PLANS.len() {
        let a = spec(k);
        if !matches!(a.mode, Mode::Door | Mode::Arch) {
            continue;
        }
        let blocked = |m: &Mesh| {
            m.idx.chunks_exact(3).any(|tri| {
                let v = |j: usize| Vec3::from(m.vtx[tri[j] as usize].p);
                let lo = v(0).min(v(1)).min(v(2));
                let hi = v(0).max(v(1)).max(v(2));
                lo.y < 1.99 && hi.x > -a.top + 0.15 && lo.x < a.top - 0.15
            })
        };
        assert!(!blocked(&build(k, 0, true)), "{} blocked", a.name);
        if a.mode == Mode::Door {
            assert!(blocked(&build(k, 0, false)), "{} still open", a.name)
        }
    }
}

// Cast a ray along the local depth axis. Ignore edge-on faces.
fn filled(mesh: &Mesh, x: f32, y: f32) -> bool {
    let at = vec3(x, y, 0.);
    mesh.idx.chunks_exact(3).any(|tri| {
        let vertex = |i: usize| Vec3::from(mesh.vtx[tri[i] as usize].p);
        let (a, b, c) = (vertex(0), vertex(1), vertex(2));
        let area = (b - a).cross(c - a).z;
        area.abs() > 1e-8
            && [(a, b), (b, c), (c, a)]
                .into_iter()
                .all(|(p, q)| (q - p).cross(at - p).z * area.signum() >= -1e-6)
    })
}

#[test]
fn pitched_roofs_have_open_trusses_and_gables_close_the_same_triangle() {
    for (start, rise) in [(504, 0.8), (514, 1.6)] {
        let gable = build(start + 9, 0, false);
        for kind in [0, 1, 2, 3, 4, 8] {
            let roof = build(start + kind, 0, false);
            let lean = kind == 8;
            let ridge = if lean { -0.8 } else { 0. };
            assert!(filled(&roof, ridge + 0.04, rise * 0.5));
            for side in [-1., 1.] {
                if lean && side < 0. {
                    continue;
                }
                for run in [0.25, 0.68, 1.1] {
                    let x = ridge + side * run;
                    let height = rise * (1. - run / BAY);
                    assert!(filled(&roof, x, 0.051));
                    assert!(filled(&roof, x, height + 0.026));
                    assert!(!filled(&roof, x, height * 0.64));
                    assert!(filled(&gable, side * run, height * 0.64));
                    assert!(!filled(&gable, side * run, height + 0.065));
                }
            }
        }
    }
}

#[test]
fn windows_keep_sightlines_below_the_glazing() {
    for (k, x) in [
        (444, 0.32),
        (445, 0.23),
        (447, 0.235),
        (450, 0.16),
        (452, 0.17),
    ] {
        let window = build(k, 0, false);
        for s in [-1., 1.] {
            for y in [1.18, 1.32, 1.39] {
                assert!(!filled(&window, s * x, y), "{} obstructed", spec(k).name);
            }
            if matches!(k, 447 | 450) {
                assert!(filled(&window, s * x, 1.84));
            }
        }
    }
}

#[test]
fn round_caps_reach_the_wall_on_all_four_sides() {
    for k in [509,519] {
        let mesh=build(k,0,false);
        for d in [Vec3::X,-Vec3::X,Vec3::Z,-Vec3::Z] {
            assert!(mesh.vtx.iter().any(|v|{
                let p=Vec3::from(v.p);
                p.y.abs()<0.001 && p.dot(d)>1.46
            }),"unseated cap {k} on {d:?}");
        }
    }
}
