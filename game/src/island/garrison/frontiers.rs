// Subregion-specific guard detachments. Validate approaches at player height.
// A group uses a stable address even when the island streams out.
fn frontiers(camps: &mut Vec<Camp>, key: world::Spec, reserved: &impl Fn(Vec3) -> bool) {
    use upland::Province::*;
    for m in atoll::islands(key.seed) {
        let mut picks: [Vec<Vec3>; 7] = Default::default();
        let mut rng = Rng::new(world::key(m.seed, 0x41a9, m.id as i32, 3, 0));
        for _ in 0..2600 {
            let u = rng.range(-104., 104.);
            let v = rng.range(-104., 104.);
            if m.margin(u, v) < 4. {
                continue;
            }
            let q = m.point(u, v, 0.);
            if flat(q).abs().max_element() > 244. {
                continue;
            }
            let h = terrain::height(q.x, q.z);
            if h < 0.62 {
                continue;
            }
            let province = upland::province_at(m, u, v, h);
            let j = match province {
                Coast => continue,
                DarkForest => 1,
                Swamp => 2,
                Plains => 3,
                Snow => 4,
                Grassland => 5,
                Meadow => 6,
            };
            picks[j].push(q.with_y(h));
            if h > 3.0 {
                picks[0].push(q.with_y(h));
            }
        }
        picks[0].sort_by(|a, b| b.y.total_cmp(&a.y));
        for (slot, points) in picks.into_iter().enumerate() {
            let class = 11 + slot;
            let group = world::key(m.seed, 0x401dea, m.id as i32, class as i32, 0);
            for q in points {
                if reserved(q)
                    || camps
                        .iter()
                        .any(|s| flat(s.p - q).length() < if slot == 0 { 19. } else { 15. })
                {
                    continue;
                }
                let Some(p) = ground(q) else { continue };
                let (u, v) = m.local(p);
                let district = upland::district(m, u, v);
                let variant = district
                    .bytes()
                    .fold(0u64, |a, b| a.wrapping_mul(31) + b as u64)
                    ^ group;
                let mut spots = Vec::<Vec3>::new();
                for j in 0..72 {
                    let s = p + random_angle(&mut rng)
                        * rng.range(
                            if slot == 0 && j < 15 { 5.3 } else { 2.2 },
                            if slot == 0 { 9.4 } else { 6.5 },
                        );
                    if spots.iter().any(|t| flat(s - *t).length() < 2.3) || reserved(s) {
                        continue;
                    }
                    let Some(t) = ground(s) else { continue };
                    if (p.y - t.y).abs() > 1.45
                        || !camp_room(t + Y * walking::EYE)
                        || !accessible(p, t)
                    {
                        continue;
                    }
                    spots.push(t);
                    if spots.len() >= 8 {
                        break;
                    }
                }
                if spots.len() < if slot == 0 { 3 } else { 5 } {
                    continue;
                }
                spots.sort_by(|a, b| b.distance_squared(p).total_cmp(&a.distance_squared(p)));
                let approach = spots.remove(0);
                let face = flat(approach - p).normalize();
                let mut roster = vec![];
                let mut props = vec![];
                let mut cache = p;
                if slot == 0 {
                    if p.distance(approach) < 4.8 || !camp_room(p + Y * walking::EYE) {
                        continue;
                    }
                    cache = spots.pop().unwrap();
                    let mut post = spawn(group, 6, 0, p);
                    post.style = 8 + (world::mix(key.seed).wrapping_add(m.id as u64) % 3) as u8;
                    roster.push(post);
                } else {
                    let set: &[(usize, u8)] = match (slot, variant % 2) {
                        (1, 0) => &[(5, 11), (4, 15), (7, 7)],
                        (1, _) => &[(5, 11), (4, 15)],
                        (2, 0) => &[(0, 13), (0, 13), (5, 12)],
                        (2, _) => &[(0, 13), (5, 12), (0, 13)],
                        (3, _) => &[(0, 16), (0, 16), (5, 2)],
                        (4, _) => &[(4, 14), (5, 11), (4, 14)],
                        (5, _) => &[(0, 17), (0, 17), (2, 0)],
                        _ => &[(4, 15), (0, 16)],
                    };
                    for (i, &(k, style)) in set.iter().enumerate() {
                        let mut post = spawn(group, k, i, spots.pop().unwrap());
                        post.style = style;
                        roster.push(post)
                    }
                }
                let propset = match slot {
                    0 => [37, 39, 38],
                    1 => [39, 42, 38],
                    2 => [38, 42, 43],
                    3 => [41, 40, 40],
                    4 => [37, 41, 39],
                    5 => [30, 31, 23],
                    _ => [22, 21, 25],
                };
                for (i, t) in spots.into_iter().take(3).enumerate() {
                    let n = propset[i];
                    let w = if n == 41 {
                        2.84
                    } else if n == 40 || n == 30 {
                        2.20
                    } else {
                        1.24
                    };
                    let h = match n {
                        41 => 4.82,
                        37 => 3.64,
                        30 | 40 => 2.31,
                        42 | 43 => 0.76,
                        _ => 1.62,
                    };
                    props.push(floor_art(
                        n,
                        t - Y * 0.17,
                        flat(p - t).normalize(),
                        w,
                        h,
                        w * 0.84,
                        w * 0.37,
                    ));
                }
                camps.push(Camp {
                    group,
                    twin: None,
                    name: TITLE[class],
                    class,
                    p,
                    face,
                    roster,
                    cache,
                    props,
                    approach,
                });
                break;
            }
        }
    }
}
pub(in crate::island) fn dragon(c: Camera) -> Option<Camera> {
    each(|camps| {
        camps
            .iter()
            .filter(|s| s.class == 11)
            .map(|s| visit(c, s.approach, s.p + Y * 1.69))
            .find(|&v| walking::valid(v))
    })
}
