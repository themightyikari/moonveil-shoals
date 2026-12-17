use super::*;
fn lot(d: terrain::District, seed: u64, index: usize, role: usize, x: f32, z: f32, r: u8) -> Lot {
    let id = world::key(seed, 0x544f574e, d.kind as i32, index as i32, role as u64);
    // Port Saffron's former oracle becomes the jeweller. Keep its original
    // address key so purchases, pending orders and bed ownership still resolve.
    let role = if d.kind == 1 && role == 8 { 24 } else { role };
    let mut parts = if matches!(role, 21..=23) {
        plans::square(d.kind, index - 100, id)
    } else {
        plans::layout(role, d.kind != 2, id)
    };
    let turn = (d.turn + r) % 4;
    let anchor = d.p + rotate(vec3(x, 0.157, z), d.turn);
    for a in &mut parts {
        a.p = anchor + rotate(a.p, turn);
        a.r = (a.r + turn) % 4;
    }
    Lot {
        id,
        role,
        district: d.kind,
        anchor,
        turn,
        parts,
        tenant: role < 16 || role == 24,
    }
}
fn shuffle(v: &mut [usize], mut k: u64) {
    for i in (1..v.len()).rev() {
        k = world::mix(k);
        v.swap(i, k as usize % (i + 1));
    }
}
fn offset(key: u64, index: usize) -> f32 {
    (world::mix(key ^ index as u64) % 201) as f32 * 0.01 - 1.
}
pub(super) fn lots(seed: u64) -> Vec<Lot> {
    let mut out = layout(seed, &terrain::districts());
    for l in &mut out {
        for a in &mut l.parts {
            if matches!(a.k, 151..=162) && a.p.y - l.anchor.y < 0.05 {
                a.p.y = terrain::floor(a.p.x, a.p.z);
            }
        }
    }
    out
}

pub(super) fn layout(seed: u64, districts: &[terrain::District]) -> Vec<Lot> {
    let mut out = vec![];
    for &d in districts {
        let mut j = 0;
        let mut place = |role, x, z, t| {
            out.push(lot(d, seed, j, role, x, z, t));
            j += 1;
        };
        let key = world::mix(seed ^ 0x4302 ^ d.kind as u64);
        match d.kind {
            0 => {
                let mut markets = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 16];
                shuffle(&mut markets, key);
                // Long civic fronts face the cross street. A side court takes
                // the player house between the walled garden and the shops.
                // Keep the old lot order even when turning a front onto a lane.
                let plots = [
                    (-18.15, -18.65, 1),
                    (-6.56, -18.14, 0),
                    (6.48, -18.86, 0),
                    (18.24, -18.8, 3),
                    (-18.55, -6.74, 1),
                    (-6.36, -5.48, 0),
                    (6.69, -6.58, 3),
                    (18.59, -2.94, 0),
                    (-17.94, 5.95, 2),
                    (-6.87, 6.75, 1),
                    (6.41, 5.60, 2),
                    (18.91, 7.81, 3),
                    (-18.79, 18.05, 1),
                    (-6.29, 17.83, 2),
                    (6.55, 18.88, 3),
                    (18.25, 18.70, 2),
                ];
                for (i, (x, mut z, mut t)) in plots.into_iter().enumerate() {
                    let role = if i < 4 {
                        [14, 13, 12, 16][i]
                    } else {
                        markets[i - 4]
                    };
                    if i == 7 && role == 16 {
                        z = -1.70;
                        t = 3;
                    }
                    if i == 11 && markets[3] == 16 {
                        z = 8.35;
                    }
                    let shift = if i % 4 == 3 { 0.09 } else { 0.32 };
                    place(
                        role,
                        x + offset(key, i) * shift,
                        z + offset(key, i + 16) * shift,
                        t,
                    )
                }
                for n in -3i32..=3 {
                    let p = n as f32 * 9.6;
                    if n.abs() == 3 {
                        place(15, p, -28.8, 0);
                        place(15, p, 28.8, 2);
                    } else {
                        place(if n == 0 { 19 } else { 20 }, p, 28.8, 0);
                        place(20, p, -28.8, 2);
                        place(20, -28.8, p, 3);
                        place(20, 28.8, p, 1);
                    }
                }
            }
            1 => {
                let mut merchants = [0, 1, 2, 3, 6, 7, 8, 11];
                shuffle(&mut merchants, key);
                for (i, role) in merchants.into_iter().enumerate() {
                    let (x, z, t) = [
                        (-12.95, -13.15, 1),
                        (-0.66, -11.10, 0),
                        (12.72, -12.22, 0),
                        (11.35, 0.58, 3),
                        (13.15, 12.91, 3),
                        (-0.83, 12.92, 2),
                        (-13.32, 11.98, 2),
                        (-11.65, -0.48, 1),
                    ][i];
                    place(
                        role,
                        x + offset(key, i) * 0.44,
                        z + offset(key, i + 8) * 0.44,
                        t,
                    );
                }
            }
            _ => {
                let mut roles = [4, 3, 6, 9, 10, 16, 17, 18];
                shuffle(&mut roles, key);
                for (i, role) in roles.into_iter().enumerate() {
                    let row = i / 2;
                    let hand = if i % 2 == 0 { -1. } else { 1. };
                    let setback = ((world::mix(key ^ i as u64) >> 6) % 21) as f32 / 10.;
                    place(
                        role,
                        hand * (9.67 + 1.1 * setback),
                        [-15.96, -5.10, 5.10, 15.96][row] + offset(key, i + 8) * 0.18,
                        if i == 0 {
                            0
                        } else if i == 7 {
                            2
                        } else if hand < 0. {
                            1
                        } else {
                            3
                        },
                    );
                }
            }
        }
        // Independent indices keep existing deeds stable when adding public plots.
        let mut extra = |i, x, z, r| out.push(lot(d, seed, 100 + i, 21 + d.kind, x, z, r));
        match d.kind {
            0 => {
                for i in 0..8 {
                    let x = [-16.5, -6.15, 6.15, 16.5][i % 4];
                    extra(
                        i,
                        x,
                        if i < 4 { -25.87 } else { 25.87 },
                        if i < 4 { 0 } else { 2 },
                    )
                }
            }
            1 => {
                for (i, (x, z, r)) in [(-3., -3., 0), (3., -3., 3), (3., 3., 2), (-3., 3., 1)]
                    .into_iter()
                    .enumerate()
                {
                    extra(i, x, z, r)
                }
            }
            _ => {
                for i in 0..8 {
                    extra(
                        i,
                        if i % 2 == 0 { -2.7 } else { 2.7 },
                        [-12.6, -1.9, 8.8, 18.47][i / 2],
                        0,
                    )
                }
            }
        }
    }
    if let Some(&d) = districts.iter().find(|d| d.kind == 0) {
        out.push(lot(d, seed, 200, PLAYER, 17.79, -10.10, 3));
    }
    out
}
