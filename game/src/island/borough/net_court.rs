//! Finished floor is the datum. Keep the locker independent so it can be
//! surveyed or dismantled without capturing the public bench or pier.
use super::*;
use awakening::{at, BAY, DECK, LOCKER};

pub(super) fn append(out: &mut Vec<Lot>, seed: u64) {
    let mut place = |role: usize, anchor: Vec3, turn: u8, mut parts: Vec<Part>| {
        for p in &mut parts {
            p.p = anchor + rotate(p.p, turn);
            p.r = (p.r + turn) % 4;
        }
        out.push(Lot {
            id: world::key(seed, 0x4e455453, 0, 0, role as u64),
            role,
            district: 2,
            anchor,
            turn,
            parts,
            tenant: false,
        });
    };
    let mut house = Vec::new();
    for x in [0., 3.2] {
        for z in [-1.6, 1.6] {
            house.push(Part::new(494, x, -0.16, z, 0));
            house.push(Part::new(504, x, 2.5, z, 0));
        }
        house.push(Part::new(513, x, 2.5, 3.07, 0));
        house.push(Part::new(513, x, 2.5, -3.07, 2));
    }
    for (k, x, z, r) in [
        (426, 0., 3.12, 0),
        (461, 3.2, 3.12, 0),
        (438, 0., -3.12, 2),
        (448, 3.2, -3.12, 2),
        (438, 4.72, -1.6, 1),
        (445, 4.72, 1.6, 1),
        (444, -1.52, -1.6, 3),
        (454, -1.52, 1.6, 3),
        (357, 0., -1.56, 0),
        (359, 1.22, -2.03, 0),
        (417, 3.43, 1.15, 3),
        (47, 3.82, -1.95, 0),
        (47, 2.96, -2.43, 0),
        (77, 0.98, 2.49, 0),
    ] {
        house.push(Part::new(k, x, 0., z, r));
    }
    place(26, at(14.85, DECK, -0.95), 3, house);
    place(
        27,
        LOCKER,
        3,
        awakening::KIT
            .iter()
            .map(|&(k, x, y, z, r)| Part::new(k, x, y, z, r))
            .collect(),
    );
    let mut pier = vec![];
    for i in -1..=2 {
        for j in -1..=0 {
            if i == 0 && j == 0 {
                continue;
            }
            pier.push(Part::new(494, i as f32 * 3.2, -0.16, j as f32 * 3.2, 0));
        }
    }
    pier.push(Part::new(26, 3.4, 0., 0.97, 2));
    pier.push(Part::new(47, -3.98, 0., -3.97, 0));
    pier.push(Part::new(78, -4.45, 0., 1.13, 0));
    pier.push(Part::new(78, 4.36, 0., 1.13, 0));
    place(
        28,
        BAY + Vec3::X * 0.8,
        0,
        pier.into_iter()
            .map(|mut p| {
                p.p.x -= 0.8;
                p
            })
            .collect(),
    );
}
