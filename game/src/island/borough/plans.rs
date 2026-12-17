//! Modular borough buildings. Every line in a plan names a real player recipe.
//! +Z is the street, the entry and night route share the centre aisle, and
//! the public workstation faces west into that aisle. All y values are in
//! metres above the finished walking surface.
use super::*;
mod homes;
mod landmarks;
mod outskirts;
mod rooms;
mod squares;
#[cfg(test)]
mod tests;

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
pub(super) fn square(kind: usize, index: usize, seed: u64) -> Vec<Part> {
    let mut p = Plan {
        parts: Vec::with_capacity(8),
        role: 21 + kind.min(3),
        rich: kind == 1,
        seed,
    };
    match kind {
        0 => p.courtyard(index),
        1 => p.market(index),
        2 => p.roadside(index),
        _ => return Vec::new(),
    }
    p.parts
}

pub(super) fn layout(role: usize, rich: bool, seed: u64) -> Vec<Part> {
    if role == 24 {
        return lapidary(rich, seed);
    }
    if role >= NAMES.len() && role != PLAYER {
        return Vec::new();
    }
    let mut p = Plan {
        parts: Vec::with_capacity(80),
        role,
        rich,
        seed,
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
    p.parts
}
// Adapt the same shopfront that occupied this plot. Replace furnishings in
// place so original piece indices and the route between bed and shop survive.
fn lapidary(rich: bool, seed: u64) -> Vec<Part> {
    let mut parts = layout(8, rich, seed);
    for part in &mut parts {
        if !part.text.is_empty() {
            part.text = "Tidecut Gems".into()
        }
        if part.p.x < 0. {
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
}
impl Plan {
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
