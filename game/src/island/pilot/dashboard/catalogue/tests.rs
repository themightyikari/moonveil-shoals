use super::*;
use std::collections::BTreeSet;

fn menu() -> Desk {
    Desk {
        sheet: Some(Sheet::Plans),
        catalogue: Catalogue::default(),
        ..Desk::default()
    }
}

#[test]
fn controller_can_reach_each_operation_by_group() {
    let mut d = menu();
    let mut tabs = vec![];
    let mut ids = BTreeSet::new();
    for (section, Section(_, pages, _)) in SECTIONS.iter().enumerate() {
        for (family, &tab) in pages.iter().enumerate() {
            d.palette_open(homestead::HAMMER);
            d.palette_groups();
            assert!(!d.palette_preview());
            assert_eq!(d.palette_accept(section), None);
            if pages.len() > 1 {
                assert_eq!(d.palette_accept(family), None);
            }
            assert_eq!(d.tab, tab);
            tabs.push(tab);
            for &id in regular(tab) {
                assert_eq!(d.plan(), id, "tab {tab}");
                ids.insert(id);
                d.move_by(1, 0);
            }
            assert_eq!(d.focus, 0);
        }
    }
    tabs.sort_unstable();
    assert_eq!(tabs, (0..PAGES).collect::<Vec<_>>());
    // Hand gear is equipped in Gear. Salvage is a hold, never a tile.
    for k in 0..BOOK + 10 {
        assert_eq!(
            ids.contains(&k),
            !matches!(k, 0 | 9 | 34 | 36 | 41),
            "plan {k}"
        )
    }
    for k in [garden::TILL, garden::GRADE, garden::PATH] {
        assert!(ids.contains(&k))
    }
}

#[test]
fn shelter_and_garden_have_short_routes() {
    let mut d = menu();
    d.palette_open(homestead::HAMMER);
    assert_eq!(d.plan(), 5);
    d.move_by(1, 0);
    assert_eq!(d.plan(), 4);
    d.move_by(0, 1);
    assert_eq!(d.plan(), 39);
    d.move_by(-1, 0);
    assert_eq!(d.plan(), 26);
    d.cycle(1);
    d.cycle(1);
    assert_eq!(d.tab, 2);
    d.cycle(-1);
    d.cycle(-1);
    assert_eq!(d.plan(), 26);
    d.palette_open(garden::TILL);
    assert_eq!(d.plan(), garden::TILL);
    d.cycle(1);
    assert_eq!(d.plan(), 151);
    d.move_by(1, 0);
    assert_eq!(d.plan(), 152);
    d.palette_open(2);
    d.move_by(-1, 0);
    assert_eq!(d.plan(), 1);
    d.palette_open(35);
    assert_eq!(d.plan(), 35);
}

#[test]
fn blueprint_focus_and_cancel_survive_picker() {
    let mut d = menu();
    d.palette_tab(BOOK_TAB);
    d.move_by(1, 0);
    d.palette_groups();
    assert!(d.palette_accept(1).is_none());
    d.move_by(0, -1);
    assert!(d.focus >= 20);
    assert_eq!(d.plan(), BOOK + 1);
    assert!(d.palette_back());
    assert!(d.palette_back());
    assert_eq!(d.plan(), BOOK + 1);
    assert!(!d.palette_back());
    d.palette_tab(BOOK_TAB);
    assert_eq!(d.plan(), BOOK);
    d.palette_tab(PINNED);
    assert_eq!(d.palette_accept(0), None);
    assert!(!d.palette_preview());
}

#[test]
fn filters_use_real_ingredients_and_keep_current_piece() {
    let mut d = menu();
    d.palette_open(442);
    assert!(d.palette_preview());
    d.palette_filter();
    assert!(!d.palette_preview());
    let stone = d
        .catalogue
        .filters(d.tab)
        .iter()
        .position(|&n| n == 2)
        .unwrap();
    assert_eq!(d.palette_accept(stone), None);
    assert_eq!(d.plan(), 442);
    assert!(d
        .catalogue
        .visible(d.tab)
        .iter()
        .all(|&k| seafaring::price(k)[1] > 0));
    d.palette_filter();
    d.palette_accept(0);
    assert_eq!(d.plan(), 442);
    d.cycle(1);
    d.cycle(-1);
    assert_eq!(d.plan(), 442);
}

#[test]
fn roof_filter_and_plant_shortcuts_do_not_overcount() {
    let mut menu = menu();
    assert_eq!(menu.catalogue.choices(&[GROUND, 21, 22, TREES]), 15);
    menu.palette_open(515);
    let opts = menu.catalogue.filters(menu.tab);
    // Every 45-degree roof requires wood. The narrower option should hide
    // tiles with additional charges for stone, fibre or iron.
    assert!(!opts.contains(&1));
    let pure = opts.iter().position(|&v| v == 5).unwrap();
    menu.palette_filter();
    assert_eq!(menu.palette_accept(pure), None);
    assert_eq!(menu.plan(), 515);
    assert!(menu.catalogue.visible(menu.tab).iter().all(|&id| {
        let [wood, s, f, i] = seafaring::price(id);
        wood > 0 && s + f + i == 0
    }));
    assert!(!menu.catalogue.visible(menu.tab).contains(&518));
}

#[test]
fn pin_round_trip_sanitizes_state_and_separates_tools() {
    let mut d = menu();
    let state = serde_json::json!({
        "pins":[515,515,9999,9,BOOK+5,37,26,1],
        "recent":[151,4,8,151,9999,35],
        "last":[515,1,151],"pages":[65,0,21]
    });
    let saved = Catalogue::decode(&state).encode();
    d.catalogue = Catalogue::decode(&saved);
    assert_eq!(d.catalogue.pinned, [515, 37, 26, 1]);
    assert_eq!(d.palette_recent(4, 1), Some(8));
    assert_eq!(d.palette_recent(151, 1), Some(37));
    for (k, id) in [(homestead::HAMMER, 515), (35, 1), (garden::TILL, 151)] {
        d.palette_open(k);
        assert_eq!(d.plan(), id);
    }
    d.palette_open(BOOK + 5);
    assert_ne!(d.plan(), BOOK + 5);
}

#[test]
fn large_favourite_pages_are_reachable() {
    let mut d = menu();
    d.catalogue.pinned = (80..=104).collect();
    d.palette_tab(PINNED);
    d.palette_event(Event::Scroll(1));
    assert_eq!(d.plan(), 90);
    d.palette_event(Event::Scroll(1));
    assert_eq!(d.plan(), 100);
    d.palette_event(Event::Scroll(1));
    assert_eq!(d.plan(), 80);
    d.move_by(0, -1);
    assert_eq!(d.plan(), 104);
}
