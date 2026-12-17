use super::*;

#[test]
fn new_and_damaged_saves_do_not_grant_drinks_or_enchantments() {
    let damaged = json!({"cask":[99,0.],"worn":CROWN,"stock":[1,2],"learned":[],"upgrades":[99]});
    for data in [Value::Null, json!({}), damaged] {
        let brew = Brewing::load(&data);
        assert!(brew.cask.is_none());
        assert_eq!(brew.attack(0) + brew.guard(), 0);
        assert!(!brew.breath());
        assert_eq!(brew.bottles, [0; 6]);
        assert!(!brew.title().is_empty());
    }
}

#[test]
fn honey_requires_a_nearby_hive_and_grows_back() {
    let mut w = Workshop::default();
    let p = Vec3::ZERO;
    assert!(w.harvest_honey(p).is_err());
    w.garden.beds.push(garden::Plot::new(1, 183, p, 0, 0));
    assert!(w.harvest_honey(p + Vec3::X * 10.).is_err());
    w.harvest_honey(p).unwrap();
    assert_eq!(w.brew.honey, 2);
    w.brew = Brewing::load(&w.brew.save());
    assert!(w.harvest_honey(p).is_err());
    w.brew_tick(75.);
    w.garden
        .beds
        .push(garden::Plot::new(2, 156, p + Vec3::Z * 2., 0, 0));
    w.harvest_honey(p).unwrap();
    assert_eq!(w.brew.honey, 6);
}

#[test]
fn one_batch_survives_reload_and_bottles_once() {
    let mut w = Workshop::default();
    w.garden.seeds = 2;
    w.bag.grass = 0;
    w.malt_grain().unwrap();
    assert_eq!((w.garden.seeds, w.brew.grain), (0, 3));
    w.garden.flask = 0;
    assert!(w.brew_batch(BEER).is_err());
    assert_eq!(w.brew.grain, 3);
    w.garden.flask = 2;
    w.brew_batch(BEER).unwrap();
    assert_eq!((w.brew.grain, w.garden.flask), (0, 1));
    assert!(w.brew_tick(12.).is_none());
    w.brew = Brewing::load(&w.brew.save());
    assert!(w.brew_batch(BEER).is_err());
    assert!(w.brew_tick(12.).is_some());
    assert!(w.brew_tick(1.).is_none());
    w.brew = Brewing::load(&w.brew.save());
    assert!(w.brew_batch(MEAD).is_err());
    w.brew_batch(BEER).unwrap();
    assert!(w.brew_batch(BEER).is_err());
    assert_eq!(w.brew.bottles[BEER], 3);
}

#[test]
fn a_shallow_water_dive_unlocks_breath_before_deep_prisms() {
    let mut w = Workshop::default();
    w.brew.bottles[BEER] = 3;
    w.tides = [2, 1];
    assert!(w.brew_batch(LUNG).is_err());
    assert!(w.fit_brew_upgrade(0, 1).is_err());
    w.bones = 1;
    assert!(w.fit_brew_upgrade(0, 0).is_err());
    assert_eq!(w.tides, [2, 1]);
    w.bones += 1;
    w.fit_brew_upgrade(0, 0).unwrap();
    assert_eq!(w.bones, 0);
    w.brew_batch(LUNG).unwrap();
    w.brew_tick(20.);
    w.brew_batch(LUNG).unwrap();
    assert_eq!(w.tides, [0, 0]);
    w.drink(LUNG).unwrap();
    assert!(w.drink(LUNG).is_err());
    assert_eq!(w.brew.bottles[LUNG], 1);
    w.brew_tick(60.);
    w.brew = Brewing::load(&w.brew.save());
    assert!(w.brew.breath());
    w.brew_tick(60.);
    assert!(!w.brew.breath());
    w.progress.level = 1;
    w.progress.copper = 2;
    assert!(w.fit_brew_upgrade(0, 1).is_err());
    assert_eq!(w.progress.copper, 2);
    w.skills.prisms = 2;
    w.fit_brew_upgrade(0, 1).unwrap();
    assert!(w.fit_brew_upgrade(0, 1).is_err());
    w.arms.goods[4] = 1;
    w.brew_batch(WARD).unwrap();
    assert_eq!(w.skills.prisms, 0);
    w.brew_tick(30.);
    w.brew_batch(WARD).unwrap();
    w.drink(WARD).unwrap();
    assert_eq!(w.brew.guard(), 3);
    w.brew_tick(150.);
    assert_eq!(w.brew.guard(), 0);
}

#[test]
fn inscriptions_replace_each_other_without_charging_for_reuse() {
    let mut w = Workshop::default();
    w.brew.bottles[MEAD] = 1;
    w.brew.bottles[BEER] = 1;
    w.bones = 2;
    w.tides[0] = 2;
    w.inscribe(EDGE).unwrap();
    assert_eq!(w.brew.attack(0), 2);
    assert_eq!(w.brew.attack(4), 0);
    assert!(w.inscribe(CROWN).is_err());
    w.inscribe(MAIL).unwrap();
    w.brew = Brewing::load(&w.brew.save());
    assert_eq!((w.brew.attack(0), w.brew.guard()), (0, 2));
    w.inscribe(EDGE).unwrap();
    assert_eq!((w.brew.attack(0), w.brew.guard()), (2, 0));
    assert_eq!((w.brew.bottles[MEAD], w.bones), (0, 0));
}

#[test]
fn drinks_change_survival_stats_and_respect_their_timers() {
    let mut w = Workshop::default();
    w.brew.bottles = [2; 6];
    w.herd.hp = 20;
    w.drink(MEAD).unwrap();
    assert_eq!(w.herd.hp, 40);
    w.drink(MEND).unwrap();
    assert_eq!(w.herd.hp, 100);
    assert!(w.drink(MEND).is_err());
    assert_eq!(w.brew.bottles[MEND], 1);
    w.drink(BEER).unwrap();
    w.controls.stamina = 5.;
    w.brew_tick(1.);
    assert_eq!(w.controls.stamina, 13.);
    w.brew_tick(89.);
    w.controls.stamina = 5.;
    w.brew_tick(1.);
    assert_eq!(w.controls.stamina, 5.);
    w.drink(MANA).unwrap();
    assert_eq!((w.arms.mana, w.arms.fed), (100., 480.));
}

#[test]
fn menus_cover_every_recipe_and_costs_have_no_duplicate_debits() {
    let mut b = Brewing::default();
    for page in 0..3 {
        b.page = page;
        for row in 0..10 {
            let name = b.option(row);
            let help = b.help(row);
            assert!(!name.is_empty() && name.chars().count() <= 27, "{name}");
            assert!(!help.is_empty() && help.chars().count() <= 80, "{help}");
        }
    }
    for price in RECIPES
        .iter()
        .map(|r| r.cost)
        .chain(SIGILS.iter().map(|s| s.cost))
        .chain(UPGRADES.iter().flatten().map(|u| u.cost))
    {
        assert!(!price.is_empty());
        for (i, (item, amount)) in price.iter().enumerate() {
            assert!(*amount > 0 && price[..i].iter().all(|(k, _)| k != item));
        }
    }
}
