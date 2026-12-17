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
