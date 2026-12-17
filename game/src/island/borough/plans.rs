//! Modular borough buildings. Every line in a plan names a real player recipe.
//! +Z is the street, the entry and night route share the centre aisle, and
//! the public workstation faces west into that aisle. All y values are in
//! metres above the finished walking surface.
use super::*;
mod courts;
mod homes;
mod kit;
mod landmarks;
mod outskirts;
mod precinct;
mod rooms;
mod squares;
#[cfg(test)]
mod tests;
mod wings;

const BAY: f32 = 3.2;
const STOREY: f32 = 2.66;
const EAVES: f32 = 2.5;
// Leave room for door jambs and column capitals within a 9.6 m plot.
const EDGE: f32 = 4.54;
const NAMES: [&str; 21] = [
    "Net and Needle",
    "Mint and Myrrh",
    "Black Gull Forge",
    "The Red Sail",
    "Tavi's Harvest",
    "The Iron Oath",
    "Honeycrust",
    "Tide Scholars",
    "The Oracle",
    "Saltwind Stables",
    "Seed Exchange",
    "Stillwater",
    "Cathedral",
    "The Crown",
    "Crown Gaol",
    "Watch House",
    "Kitchen Garden",
    "For Sale",
    "Old Armoury",
    "Gate Watch",
    "Outer Wall",
];
const WORK: [usize; 16] = [
    417, 350, 40, 415, 26, 26, 347, 419, 362, 26, 414, 344, 344, 362, 362, 26,
];

/// Public spaces use the same foundation datum as buildings. Local front is
/// +Z at the port. Hamlet beds turn to face the lane on alternating sides.
#[cfg(test)]
fn square(kind: usize, index: usize, seed: u64) -> Vec<Part> {
    plaza(kind, index, seed, (seed % 4) as usize)
}

// Outer plots face the cart lane. Each rail, trough, crate and plant is a
// separate player item. The middle strip is open to the street on both plots.
pub(super) fn farmyard(stock: bool, seed: u64) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut add = |k, x, z, r| parts.push(Part::new(k, x, -0.178, z, r));
    for hand in [-1., 1.] {
        for z in [-3.2, 0., 3.2] {
            add(534, hand * 3.18, z, if hand > 0. { 1 } else { 3 });
        }
        add(534, hand * 1.6, -4.74, 2);
        if stock {
            add(534, hand * 1.6, 1.14, 0);
        }
    }
    if stock {
        add(347, -1.92, -2.9, 1);
        add(347, 1.92, -2.9, 1);
        add(387, 2.31, 1.96, 0);
        add(387, 1.57, 2.12, 2);
        add(42, -2.01, 2.49, 0);
        add(47, 2.15, 3.54, 2);
        add(155, 0., -3.81, 0);
    } else {
        let crops = [151, 152, 153, 157, 158, 160, 161];
        for (i, x) in [-2.32, -1.14, 1.14, 2.32].into_iter().enumerate() {
            let veg = crops[world::mix(seed ^ i as u64) as usize % crops.len()];
            for j in 0..5 {
                add(veg, x, -1.96 + j as f32 * 1.43, ((i + j) % 4) as u8);
            }
        }
        add(154, -1.82, -3.76, 0);
        add(155, 1.82, -3.76, 0);
    }
    parts
}

// Public gardens are numbered separately from the old verge decorations.
pub(super) fn court(index: usize, seed: u64, district: usize, compact: bool) -> Vec<Part> {
    let mut p = Plan {
        parts: Vec::with_capacity(24),
        role: 21,
        rich: false,
        seed,
        district,
    };
    if compact {
        p.seating_garden(index);
    } else {
        p.gathering_place(index);
    }
    p.parts
}

pub(super) fn plaza(kind: usize, index: usize, seed: u64, district: usize) -> Vec<Part> {
    let mut p = Plan {
        parts: Vec::with_capacity(8),
        role: 21 + kind.min(3),
        rich: kind == 1,
        seed,
        district,
    };
    match kind {
        0 => p.courtyard(index),
        1 => p.market(index),
        2 => p.roadside(index),
        _ => return Vec::new(),
    }
    p.square_finish(kind, index);
    p.parts
}

#[cfg(test)]
pub(super) fn layout(role: usize, rich: bool, seed: u64) -> Vec<Part> {
    house_plan(role, rich, seed, (seed % 4) as usize)
}

pub(super) fn house_plan(role: usize, rich: bool, seed: u64, district: usize) -> Vec<Part> {
    if role == 24 {
        return lapidary(rich, seed, district);
    }
    if role >= NAMES.len() && role != PLAYER {
        return Vec::new();
    }
    let mut p = Plan {
        parts: Vec::with_capacity(80),
        role,
        rich,
        seed,
        district,
    };
    match role {
        0..=10 | 15 => p.house(),
        11..=14 => p.landmark(),
        16 => p.garden(),
        17 | 18 => p.ruin(),
        19 => p.gate(),
        20 => p.curtain(),
        PLAYER => p.player_house(),
        _ => unreachable!(),
    }
    // Add the bearing courses last. Previously saved demolition records and
    // custom signs continue to refer to the same indexes in each lot.
    p.stair_headers();
    // The lower tower has a free bay under the upstairs cask or book rack.
    // Append the new station without renumbering existing pieces.
    if role == 7 || (role == 3 && rich) {
        let k = if role == 7 {
            furnish::ENCHANT
        } else {
            furnish::BREW
        };
        p.add(k, -BAY, 0., 2.21, 2);
    }
    match role {
        0..=10 | 15..=18 | PLAYER => p.sections(),
        11..=14 | 19 | 20 => p.fort_sections(),
        _ => (),
    }
    p.precinct_finish();
    p.parts
}
// Adapt the same shopfront that occupied this plot. Replace furnishings in
// place so original piece indices and the route between bed and shop survive.
fn lapidary(rich: bool, seed: u64, district: usize) -> Vec<Part> {
    let mut parts = house_plan(8, rich, seed, district);
    for part in &mut parts {
        if !part.text.is_empty() {
            part.text = "Tidecut Gems".into()
        }
        if part.p.x < 0. || part.p.y >= STOREY {
            continue;
        }
        match part.k {
            362 => part.k = furnish::LAPIDARY,
            409 => *part = Part::new(409, 3.18, 0.89, 1.88, 3),
            // The old sandglass fits on the clear corner of the lap. Move
            // the display globe to the storeroom and give it real scales.
            410 => *part = Part::new(410, 2.11, 0.93, -0.72, 0),
            406 => *part = Part::new(418, 2.89, 0.93, -0.72, 0),
            373 => *part = Part::new(411, 2.18, 0.82, -2.38, 0),
            385 => *part = Part::new(407, 3.26, 0.82, -2.38, 0),
            363 => *part = Part::new(344, 2.81, 0., -2.38, 0),
            416 => *part = Part::new(393, 2.61, 0.82, -2.38, 0),
            _ => {}
        }
    }
    parts
}

struct Plan {
    parts: Vec<Part>,
    role: usize,
    rich: bool,
    seed: u64,
    district: usize,
}
impl Plan {
    fn district_style(&self) -> usize {
        self.district
    }
    // Independent streams let a new decorative choice leave the house shape
    // and resident route unchanged on existing islands.
    fn choose(&self, salt: u64, options: &[usize]) -> usize {
        let mut v = self.seed ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ self.role as u64;
        v = (v ^ (v >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        v = (v ^ (v >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        options[(v ^ (v >> 31)) as usize % options.len()]
    }
    fn add(&mut self, k: usize, x: f32, y: f32, z: f32, r: u8) {
        self.parts.push(Part::new(k, x, y, z, r));
    }
    fn group(&mut self, y: f32, items: &[(usize, f32, f32, u8)]) {
        for &(k, x, z, r) in items {
            self.add(k, x, y, z, r)
        }
    }
    fn sign(&mut self, k: usize, x: f32, z: f32) {
        self.parts
            .push(Part::sign(k, x, 0., z, 0, NAMES[self.role]));
    }
    fn deck(&mut self, k: usize, x: f32, y: f32, z: f32) {
        self.add(k, x, y - 0.16, z, 0)
    }
    // Roofing runs along the ridge. Close only exposed ends so adjoining
    // tiles share one continuous loft.
    fn ridge(&mut self, k: usize, x: f32, y: f32, z: f32, r: u8, front: bool, back: bool) {
        self.add(k, x, y, z, r);
        let cap = if k >= 514 { 523 } else { 513 };
        let (dx, dz) = if r == 0 { (0., 1.47) } else { (1.47, 0.) };
        if front {
            self.add(cap, x + dx, y, z + dz, r)
        }
        if back {
            self.add(cap, x - dx, y, z - dz, r + 2)
        }
    }
    fn bed(&mut self, x: f32, z: f32) {
        self.add(357, x, 0., z, 0);
        // The west chamber in a civic building uses the nearby linen press instead.
        if x == 0. {
            self.add(359, x + 1.22, 0., z - 0.47, 0);
            self.add(
                if self.rich { 412 } else { 411 },
                x + 1.22,
                0.68,
                z - 0.47,
                0,
            );
        }
    }
    // An upper deck one bay short leaves a well over the ladder. The highest
    // tread meets the edge of the next floor, never its underside.
    fn climb(&mut self, x: f32, y: f32, landing: f32, front: bool) {
        self.add(
            furnish::LADDER,
            x,
            y,
            landing
                + if front {
                    -furnish::HALF_FLIGHT
                } else {
                    furnish::HALF_FLIGHT
                },
            if front { 2 } else { 0 },
        )
    }
    fn stair_headers(&mut self) {
        // Decks carry the upper walls everywhere except the open stair bay.
        // In that bay tie the walls together around the outside of the well.
        // The landing edge stays clear over the high end of the flight.
        let y = STOREY - 0.24;
        match self.role {
            3 if !self.rich => (),
            3 | 5 | 7 | 15 | 19 => {
                let k = match self.role {
                    3 | 5 => 485,
                    7 => 491,
                    _ => 490,
                };
                let side = if self.role == 19 { 1. } else { -1. };
                self.add(k, side * BAY, y, side * 3.12, 0);
                for x in [EDGE, 1.6] {
                    self.add(k, side * x, y + 0.006, side * 1.6, 1);
                }
            }
            11..=13 => {
                let k = if self.role == 13 { 490 } else { 489 };
                self.add(k, BAY, y, -EDGE, 0);
                self.add(k, EDGE, y + 0.006, -BAY, 1);
            }
            _ => (),
        }
    }
}
// Bearing and tile count for the visible courses around a round roof or bed.
// The source plans have two radial rows of tiles or four stacked rows of logs.
pub(in crate::island) fn round_course(kind: usize) -> (usize, f32) {
    let (id, unit, rows) = match kind {
        509 => ("26_tar_round_top", "darkwood_roof_ocorner", 2),
        519 => ("45_round_top", "darkwood_roof_ocorner_45", 2),
        39 => ("deathring", "wood_wall_log", 4),
        _ => ("little_wood_ring", "wood_wall_quarter", 1),
    };
    let s = kit::section(id);
    (s.count(unit) / rows, s.seat.radians)
}
pub(in crate::island) fn stair_courses() -> usize {
    let s = kit::section("stone_stairs");
    let (offset, _) = s.attach('W', s, 'E').unwrap();
    let run = s.seat.project(offset, Vec3::ZERO, 0, 1.);
    debug_assert!((run.z - 2. * run.y).abs() < 0.01);
    s.count("stone_stair")
}
