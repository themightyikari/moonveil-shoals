use super::*;

#[test]
fn awakening_locker_uses_stock_and_keeps_the_source_when_revised() {
    let kit = locker_plan();
    let mut cost = Bill::default();
    cost.0[0] = 14;
    cost.0[10] = 8;
    assert_eq!(cost, kit.cost());
    let mut load = Bill::default();
    load.0[0] = 8;
    load.0[10] = 3;
    let (pocket, paid, due) = cost.contribute(Bill::default(), load).unwrap();
    assert!(pocket.is_empty());
    assert_eq!(paid, load);
    assert_eq!((due.0[0], due.0[10]), (6, 5));
    let mut alt = kit.clone();
    alt.parts[2].k = 444;
    assert_eq!((alt.cost().0[0], alt.cost().0[10]), (16, 5));
    assert_eq!(kit.cost(), cost);
    for turn in 0..4 {
        let q = vec3(-50., 0.72, -44.);
        let parts = kit.project(Pose { pos: q, turn });
        assert_eq!(parts.len(), 6);
        let mut sites = vec![];
        for p in parts {
            let site = harbor::Site { p: p.p, k: p.k, rot: p.turn };
            for &s in &sites {
                assert!(!furnish::overlaps(s, site), "Conflicting parts {} and {}", s.k, p.k);
            }
            sites.push(site);
        }
        assert_eq!(sites[1].rot, turn);
        assert_eq!(sites[0].p, q);
    }
}

fn fixture() -> Project {
    Project {
        index: 0,
        pose: Pose {
            pos: vec3(10., 4., 80.),
            turn: 2,
        },
        paid: Bill::default(),
    }
}

#[test]
fn one_payment_finishes_even_if_materials_are_split_across_trips() {
    let lib = Library::default();
    let price = lib.plans[1].cost();
    assert!(price.0[0] > 30 && price.0[1] > 0 && price.0[10] > 0);
    let mut logs = Bill::default();
    logs.0[0] = 12;
    let (wallet, paid, due) = price.contribute(Bill::default(), logs).unwrap();
    assert!(wallet.is_empty());
    assert_eq!(paid, logs);
    assert_eq!(due.0[0], price.0[0] - 12);
    assert!(price.contribute(paid, wallet).is_err());
    let (left, total, remaining) = price.contribute(paid, price).unwrap();
    assert_eq!(left, logs);
    assert_eq!(total, price);
    assert!(remaining.is_empty());
}
#[test]
fn occupied_project_resumes_or_refunds_once() {
    let mut w = Workshop::default();
    let mut bill = Bill::default();
    bill.0[0] = 5;
    w.blueprints.active = Some(Project {
        paid: bill,
        ..fixture()
    });
    let data = w.blueprints.save();
    w.blueprints = Library::load(&data);
    assert_eq!(w.bp_active(), Some(0));
    assert_eq!(w.blueprints.active.as_ref().unwrap().paid, bill);
    assert!(w.bp_delete(0).is_err());
    let before = w.timber;
    w.bp_cancel();
    w.bp_cancel();
    assert_eq!(w.timber, before + 5);
    assert!(w.bp_active().is_none());
    assert!(Library::load(&w.blueprints.save()).active.is_none());
}
#[test]
fn project_survives_a_removed_shared_design() {
    let mut lib = Library::default();
    lib.active = Some(fixture());
    let mut v = lib.save();
    v["plans"] = json!([]);
    let mut saved = Library::load(&v);
    assert_eq!(saved.plans.len(), 1);
    assert_eq!(saved.plans[0].name, "Shore shelter");
    assert_eq!(saved.local, Some(0));
    saved.close();
    assert!(saved.plans.is_empty());
}
#[test]
fn all_quarter_turns_preserve_signed_shop_inventory_and_local_axes() {
    let lib = Library::default();
    let plan = &lib.plans[1];
    let pos = vec3(23., 2., -7.);
    for r in 0..4 {
        let projected = plan.project(Pose { pos, turn: r });
        let sign = projected.iter().find(|a| a.k == 423).unwrap();
        assert_eq!(sign.text, "FRESH FISH");
        let mut fittings = vec![];
        for (a, b) in projected.iter().zip(&plan.parts) {
            assert!((rotate(a.p - pos, 4 - r) - b.p).length() < 0.00001);
            assert_eq!(a.turn, (b.turn + r) % 4);
            if a.k >= 344 {
                let s = harbor::Site {
                    k: a.k,
                    p: a.p,
                    rot: a.turn,
                };
                for &q in &fittings {
                    assert!(!furnish::overlaps(q, s), "{q:?} intersects {s:?}");
                }
                fittings.push(s);
            }
        }
    }
}
#[test]
fn no_hulls_live_tools_or_invalid_parts_in_the_catalog() {
    for k in [
        0,
        1,
        2,
        3,
        9,
        34,
        35,
        36,
        37,
        38,
        41,
        261,
        262,
        263,
        264,
        265,
        furnish::END,
    ] {
        let v = json!({"name":"bad","parts":[[k,[0,0,0],0,[0,0,0],""]]});
        assert!(Design::decode(&v).is_none());
    }
}
#[test]
fn gatehouse_walks_under_the_arcade_and_through_an_open_gate() {
    let lib = Library::default();
    let gate = &lib.plans[2];
    assert_eq!(gate.name, "Saltwatch gatehouse");
    assert!(gate.parts.len() <= 60);
    for r in 0..4 {
        let pos = vec3(-437., 3., 208.);
        let mut pieces = Vec::new();
        for part in gate
            .project(Pose { pos, turn: r })
            .iter()
            .filter(|a| a.k >= 344)
        {
            let s = harbor::Site {
                k: part.k,
                p: part.p,
                rot: part.turn,
            };
            for a in &pieces {
                assert!(!furnish::overlaps(*a, s), "{a:?} intersects {s:?}")
            }
            pieces.push(s);
            let v = furnish::Item {
                s,
                text: String::new(),
                open: s.k == 432,
            };
            for i in -16..=16 {
                let eye = pos + rotate(vec3(0., 1.62, i as f32 * 0.2), r);
                assert!(
                    !furnish::blocks(&v, eye, 1.62),
                    "{s:?} blocks the central lane"
                );
            }
        }
    }
}
#[test]
fn timber_shapes_and_refined_materials_follow_normal_costs() {
    let parts = (4..furnish::END)
        .filter(|k| !matches!(k,9|34..=38|41|261..=265))
        .map(|k| Part::new(k, Vec3::ZERO, 0))
        .collect();
    let plan = Design {
        name: "A".into(),
        parts,
    };
    let bill = plan.cost();
    assert_eq!(bill.0[16], 12);
    assert_eq!(bill.0[7], 1);
    assert!(bill.0[12..16].iter().all(|&n| n > 0));
    let encoded = plan.encode();
    assert_eq!(Design::decode(&encoded).unwrap().cost(), bill);
}
#[test]
fn paid_partial_materials_do_not_overflow_on_cancel() {
    let mut full = Bill([u32::MAX; 17]);
    assert!(!full.refund(Bill([1; 17])));
    assert_eq!(full, Bill([u32::MAX; 17]));
}
#[test]
fn catalogs_cannot_overwrite_a_newer_session() {
    let root = std::env::temp_dir().join(format!(
        "shoals-blueprints-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let a = Library::default();
    let sig = archive::publish(&root, None, &a.plans).unwrap();
    let mut b = Library::default();
    b.open(&root).unwrap();
    assert_eq!(b.digest, Some(sig));
    assert!(a.plans == b.plans);
    b.plans[1].name = "Harbour house".into();
    archive::publish(&root, b.digest, &b.plans).unwrap();
    assert!(archive::publish(&root, Some(sig), &a.plans).is_err());
    let mut c = Library::default();
    c.open(&root).unwrap();
    assert_eq!(c.plans[1].name, "Harbour house");
    assert!(c.active.is_none());
    std::fs::remove_file(root.join("catalog.json")).unwrap();
    std::fs::remove_file(root.join(".lock")).unwrap();
    std::fs::remove_dir(root).unwrap();
}
