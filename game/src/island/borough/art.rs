use super::*;
mod awning;
mod edging;
mod material;
pub(super) use awning::{fish_counter, market_light};
pub(in crate::island) fn visible(eye: Vec3) -> Vec<(usize, u64)> {
    if world::active().generator < 12 {
        return vec![];
    }
    ensure();
    COUNTY.with_borrow(|c| {
        c.lots
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let d = b.anchor.distance_squared(eye);
                (d < 126. * 126.).then_some((
                    i,
                    *c.changes.get(&b.id).unwrap_or(&c.rev) * 4
                        + if d > 48. * 48. {
                            2
                        } else if d > 21. * 21. {
                            1
                        } else {
                            0
                        },
                ))
            })
            .collect()
    })
}
pub(in crate::island) fn scene(m: &mut Mesh, i: usize, level: u64) {
    COUNTY.with_borrow(|c| {
        let b = &c.lots[i];
        if b.role == 28 { awakening::scenery(m,level); }
        let finish = material::district(c.spec.unwrap_or_else(world::active).seed, b.district);
        for (j, a) in b.parts.iter().enumerate() {
            if !c.intact(b, j) {
                continue;
            }
            // Cache the anvil and bread oven with their supporting pieces.
            // They stay in the shop while the owner is out or asleep.
            if level < 2 && matches!((b.role, a.k), (2, 40) | (6, 347)) {
                life::fixtures(
                    m,
                    b.role,
                    b.at(vec3(0., 0., 1.15)),
                    rotate(Vec3::Z, b.turn),
                    level == 0,
                );
            }
            if level < 2 && awning::fish_counter(b, a) {
                awning::draw(m, a, level == 0);
            }
            let first = m.vtx.len();
            match a.k {
                furnish::LADDER if matches!(b.role,11..=15|19|20) => {
                    joinery::stone_flight(m,a.site(),plans::stair_courses());
                }
                k if (furnish::FIRST..furnish::END).contains(&k) => {
                    let spec = furnish::spec(a.k);
                    if level >= 1 && spec.mode == furnish::Mode::Prop {
                        continue;
                    }
                    if level >= 2
                        && matches!(spec.mode, furnish::Mode::Furniture | furnish::Mode::Sign)
                    {
                        continue;
                    }
                    let mut item = a.item(c.open(b, j));
                    if let Some(s) = c.log.labels.get(&b.key(j)) {
                        item.text = s.clone()
                    }
                    furnish::draw(m, &item)
                }
                26 if level < 2 => {
                    let mut w = construction::replica::Batch::default();
                    w.push(22, a.p, a.r, Vec3::ZERO);
                    w.draw(m, 0)
                }
                // The flame itself is drawn in firelight().
                39 if level<2 && b.role==17 => edging::ring(m,a,level==0),
                42..=79 if level < 2 => campart::draw(m, a.k - 42, a.p, a.r, 0., level == 0, 0),
                151..=162 | 165 if level < 2 => {
                    if (154..=156).contains(&a.k) && matches!(b.role,22|23) {
                        edging::ring(m,a,level==0);
                    }
                    let mut crop = garden::Plot::new(b.key(j), a.k, a.p, a.r, 0);
                    crop.growth = if c.log.crops.contains_key(&b.key(j)) {
                        0.24
                    } else {
                        1.
                    };
                    crop.render(m)
                }
                _ => {}
            }
            if b.role < 26 && (furnish::BUILD..=furnish::LADDER).contains(&a.k) {
                finish.apply(&mut m.vtx[first..], a, b.anchor.y);
            }
        }
    })
}
pub(in crate::island) fn streets(mut pave: impl FnMut(terrain::District, &[[f32; 4]])) {
    // Local bounds in metres. Take the union before cutting any stone so
    // the square and every intersection are part of the same pavement.
    ensure();
    for d in terrain::districts() {
        if world::active().generator>=13 {
            let town = super::streets::plan(world::active().seed,d.kind);
            pave(d,&town.blocks);
            continue;
        }
        let mut blocks = Vec::new();
        match d.kind {
            0 => {
                blocks.push([-1.65, -26., 1.65, 32.]);
                // Break the east cross street at the garden. Its narrower
                // return serves the private court and the stairs behind it.
                blocks.extend([
                    [-25.7, -25.7, -23.6, 25.7],
                    [23.6, -25.7, 25.7, 25.7],
                    [-25.7, -25.7, 25.7, -23.6],
                    [-25.7, 23.6, 25.7, 25.7],
                    [-13.53, -24.3, -11.2, 13.35],
                    [-13.8, 11.0, -11.78, 24.3],
                    [11.4, -24.3, 13.51, 24.3],
                    [-24.5, -13.29, 13.0, -11.47],
                    [-24.5, -1.29, 12.8, 1.27],
                    [-24.5, 11.26, 12.8, 13.37],
                    [12., 1.48, 24.5, 2.9],
                    [12., 12.88, 24.5, 14.02],
                    [11.94, -12.74, 15.26, -7.38],
                ]);
            }
            1 => {
                blocks.extend([
                    [-7.33, -7.33, 7.33, 7.33],
                    [-7.81, -16., -5.4, 16.],
                    [4.72, -16., 7.33, 16.],
                    [-16., -7.12, 16., -5.01],
                    [-16., 5., 16., 7.33],
                ]);
            }
            _ => blocks.push([-1., -21., 1., 21.]),
        }
        // Doorsteps follow the actual frontage, including the two cottages
        // that open onto a transverse path instead of the central lane.
        COUNTY.with_borrow(|county| {
            for lot in county
                .lots
                .iter()
                .filter(|l| l.district == d.kind && (matches!(l.role,0..=14|16..=18|24|PLAYER)))
            {
                let x = if lot.role == PLAYER { 1.6 } else { 0. };
                let step = if matches!(lot.role, 11..=14 | 16) {
                    4.35
                } else {
                    3.0
                };
                let q = local(lot.at(vec3(x, 0., step)) - d.p, d.turn);
                let mut end = local(lot.at(vec3(x, 0., 5.16)) - d.p, d.turn);
                if d.kind == 2 {
                    blocks.push([end.x.min(0.), end.z - 0.68, end.x.max(0.), end.z + 0.68]);
                } else if (lot.turn + d.turn) % 2 == 1 {
                    let axis = if d.kind == 0 { 12.3 } else { 6. };
                    end.x = (end.x / axis).round() * axis;
                } else {
                    let axis = if d.kind == 0 { 12.3 } else { 6. };
                    end.z = (end.z / axis).round() * axis;
                }
                let low = q.min(end);
                let high = q.max(end);
                blocks.push([low.x - 0.68, low.z - 0.68, high.x + 0.68, high.z + 0.68]);
            }
        });
        pave(d, &blocks);
    }
}
