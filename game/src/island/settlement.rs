//! Discoveries belong to a saved world. Two homes in that world can show different records.
use super::{atlas, habitat, harbor::Site, terrain, world, Camera};
use glam::{vec3, Vec3};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeMap};
const ITEMS: [(&str, [u32; 4], [f32; 3]); 44] = [
    ("Corner cupboard", [3, 0, 0, 0], [0.630, 2.100, 0.350]),
    ("Carved daybed", [3, 0, 1, 0], [1.050, 0.920, 0.530]),
    ("Round mess table", [3, 0, 0, 0], [0.750, 0.880, 0.750]),
    ("Folding seat", [1, 0, 0, 0], [0.310, 0.970, 0.325]),
    ("Reed cushion", [0, 0, 1, 0], [0.500, 0.230, 0.435]),
    ("Shell curtain", [2, 0, 1, 0], [0.940, 2.340, 0.195]),
    ("Patterned rug", [0, 0, 1, 0], [0.990, 0.040, 0.800]),
    ("Room screen", [2, 0, 1, 0], [0.935, 1.880, 0.200]),
    ("Writing desk", [2, 0, 0, 0], [0.825, 1.180, 0.435]),
    ("Map shelf", [3, 0, 0, 0], [0.725, 1.750, 0.250]),
    ("Display case", [2, 1, 0, 0], [0.725, 1.410, 0.310]),
    ("Ceiling fan", [2, 0, 1, 0], [0.875, 2.770, 0.960]),
    ("Palm pennant", [2, 0, 0, 0], [0.210, 3.400, 0.210]),
    ("Harbor flag", [2, 0, 1, 0], [0.250, 5.000, 0.250]),
    ("Painted lintel", [3, 0, 0, 0], [1.400, 2.860, 0.270]),
    ("Shell mosaic", [1, 1, 0, 0], [0.640, 1.700, 0.230]),
    ("Braided post wrap", [1, 0, 1, 0], [0.270, 1.720, 0.270]),
    ("Turtle carving", [2, 0, 0, 0], [0.620, 1.660, 0.320]),
    ("Woven wall fan", [2, 0, 0, 0], [0.650, 1.730, 0.240]),
    ("Wind chime", [1, 0, 1, 0], [0.590, 1.740, 0.310]),
    ("Tide mural", [1, 1, 0, 0], [0.650, 1.720, 0.230]),
    ("Ceramic plaque", [1, 1, 0, 0], [0.575, 1.700, 0.245]),
    ("Herb pendant", [1, 0, 1, 0], [0.490, 1.720, 0.260]),
    ("Welcome arch", [4, 0, 0, 0], [1.400, 3.000, 0.310]),
    ("Survey board", [2, 0, 0, 0], [1.050, 2.100, 0.250]),
    ("Specimen stand", [1, 0, 0, 0], [0.430, 1.280, 0.430]),
    ("Relief rubbing desk", [2, 1, 0, 0], [0.825, 1.240, 0.480]),
    ("Deepwater marker", [1, 0, 1, 0], [0.425, 2.200, 0.425]),
    ("Dive tether", [1, 0, 1, 0], [0.475, 1.440, 0.500]),
    ("Ballast cradle", [1, 2, 0, 0], [0.615, 0.790, 0.400]),
    ("Sample wash", [1, 1, 0, 0], [0.650, 0.880, 0.360]),
    ("Atlas cabinet", [3, 1, 0, 0], [0.710, 2.200, 0.395]),
    ("Relic plinth", [1, 2, 0, 0], [0.550, 1.890, 0.550]),
    ("Waterproof cache", [2, 0, 1, 0], [0.690, 0.910, 0.475]),
    ("Lotus basin", [0, 2, 0, 0], [0.860, 0.770, 0.860]),
    ("Canal step", [1, 1, 0, 0], [1.190, 0.140, 0.725]),
    ("Boardwalk junction", [3, 0, 0, 0], [1.600, 0.140, 1.600]),
    ("Banyan seat", [3, 0, 0, 0], [1.020, 1.510, 0.500]),
    ("Water court", [1, 4, 0, 0], [1.295, 1.670, 1.295]),
    ("Bell pavilion", [5, 1, 0, 0], [1.560, 3.460, 1.560]),
    ("Rain shelter", [4, 0, 2, 0], [1.560, 3.280, 1.560]),
    ("Festival platform", [4, 0, 0, 0], [1.600, 0.180, 1.600]),
    ("Watch balcony", [4, 0, 0, 0], [1.600, 0.180, 1.600]),
    ("Observation deck", [4, 0, 0, 0], [1.600, 0.180, 1.600]),
];
pub(super) fn name(k: usize) -> &'static str {
    ITEMS[k - 300].0
}
pub(super) fn price(k: usize) -> [u32; 4] {
    ITEMS[k - 300].1
}
pub(super) fn dims(k: usize) -> Vec3 {
    Vec3::from_array(ITEMS[k - 300].2)
}
pub(super) fn help(k: usize) -> &'static str {
    match k {
        324 | 308 | 309 | 331 => "Read a discovery and its chart coordinates.",
        325 | 310 | 332 => "Place a keepsake. Interact to change the exhibit.",
        326 => "Print a temple rubbing collected underground.",
        327 => "Mark a dive site in deep water.",
        328 => "Fit a rope float for marking a dive.",
        329 => "Store stone weights beside the slip.",
        330 => "Examine a reef cutting at the wash basin.",
        333 => "Keep your island records beside the pier.",
        312..=323 => "Interact to use colours from another discovery.",
        334..=343 => "Set out a courtyard. Interact to change its pattern.",
        _ => "Furnish a room. Interact to select a local design.",
    }
}
#[derive(Default)]
struct Album {
    cards: Vec<Card>,
    pins: BTreeMap<u64, u64>,
}
#[derive(Clone, Copy)]
struct Card {
    key: u64,
    kind: usize,
    x: i32,
    z: i32,
    depth: i32,
}
thread_local! { static BOOK:RefCell<Album>=RefCell::new(Album::default()); }
fn socket(s: Site) -> u64 {
    world::key(
        world::active().seed,
        0x50494e,
        (s.p.x * 16.).round() as i32,
        (s.p.z * 16.).round() as i32,
        s.k as u64,
    )
}
pub(super) fn forget(s: Site) {
    BOOK.with_borrow_mut(|a| {
        a.pins.remove(&socket(s));
    })
}
pub(super) fn save() -> Value {
    BOOK.with_borrow(|a|json!({"seed":world::active().seed,"cards":a.cards.iter().map(|q|(q.key,q.kind,q.x,q.z,q.depth)).collect::<Vec<_>>(),"pins":a.pins}))
}
pub(super) fn load(v: &Value) {
    let mut a = Album::default();
    if v["seed"].as_u64() == Some(world::active().seed) {
        let mut seen = std::collections::BTreeSet::new();
        if let Some(rows) = v["cards"].as_array() {
            for row in rows.iter().take(256) {
                if let Ok((key, kind, x, z, depth)) =
                    serde_json::from_value::<(u64, usize, i32, i32, i32)>(row.clone())
                {
                    let q = Card {
                        key,
                        kind,
                        x,
                        z,
                        depth,
                    };
                    if q.kind <= 7
                        && q.x.unsigned_abs() < 2000
                        && q.z.unsigned_abs() < 2000
                        && seen.insert(q.key)
                    {
                        a.cards.push(q)
                    }
                }
            }
        }
        if let Ok(pins) = serde_json::from_value::<BTreeMap<u64, u64>>(v["pins"].clone()) {
            a.pins
                .extend(pins.into_iter().filter(|(_, k)| seen.contains(k)).take(256))
        }
    }
    BOOK.set(a);
}
impl Card {
    fn label(self) -> String {
        let name = if self.kind == 7 {
            "Temple rubbing"
        } else {
            atlas::NAMES[self.kind]
        };
        format!(
            "{}    E {:+}   S {:+}   Depth {} m",
            name, self.x, self.z, self.depth
        )
    }
}
fn find(p: Vec3) -> Option<Card> {
    let k = terrain::sites();
    let (kind, key) = if let Some(site) = k.iter().find(|s| s.guard(p)) {
        (
            7,
            world::key(world::active().seed, 0x54454d50, 0, 0, site.salt),
        )
    } else if p.y < -0.65 && p.y - terrain::floor(p.x, p.z) < 6. {
        let b = habitat::sample(p).dominant();
        (
            b,
            world::key(
                world::active().seed,
                0x52454546,
                (p.x / 64.).floor() as i32,
                (p.z / 64.).floor() as i32,
                b as u64,
            ),
        )
    } else {
        return None;
    };
    Some(Card {
        kind,
        key,
        x: p.x.round() as i32,
        z: p.z.round() as i32,
        depth: (-p.y).max(0.).round() as i32,
    })
}
pub(super) fn survey(c: Camera) -> String {
    let Some(q) = find(c.eye) else {
        return "Survey inside a temple or dive within 6 m of the reef floor".into();
    };
    BOOK.with_borrow_mut(|a| {
        if let Some(d) = a.cards.iter().find(|d| d.key == q.key) {
            return format!("Recorded    {}", d.label());
        }
        if a.cards.len() >= 256 {
            return "All 256 pages filled".into();
        }
        a.cards.push(q);
        format!("Page {}    {}", a.cards.len(), q.label())
    })
}
fn eligible(s: Site, q: Card) -> bool {
    match s.k {
        326 | 332 => q.kind == 7,
        325 | 330 => q.kind < 7,
        _ => true,
    }
}
fn selected(a: &Album, s: Site) -> Option<Card> {
    let pinned = a.pins.get(&socket(s));
    a.cards
        .iter()
        .copied()
        .find(|q| Some(&q.key) == pinned)
        .or_else(|| a.cards.iter().copied().find(|q| eligible(s, *q)))
}
pub(super) fn use_site(s: Site, _c: Camera) -> String {
    BOOK.with_borrow_mut(|a| {
        let Some(now) = selected(a, s) else {
            return if matches!(s.k, 326 | 332) {
                "Collect a temple rubbing with View + Up or Shift+E"
            } else {
                "Dive near the seabed and press View + Up or Shift+E"
            }
            .into();
        };
        let index = if a.pins.contains_key(&socket(s)) {
            let start = a.cards.iter().position(|q| q.key == now.key).unwrap();
            (1..=a.cards.len())
                .map(|i| (start + i) % a.cards.len())
                .find(|&i| eligible(s, a.cards[i]))
                .unwrap_or(start)
        } else {
            a.cards.iter().position(|q| q.key == now.key).unwrap()
        };
        let q = a.cards[index];
        a.pins.insert(socket(s), q.key);
        format!("Page {} of {}    {}", index + 1, a.cards.len(), q.label())
    })
}
pub(super) fn style(s: Site) -> (Vec3, usize, bool) {
    let card = BOOK.with_borrow(|a| selected(a, s));
    let fallback = world::key(
        world::active().seed,
        0x464c4147,
        (s.p.x / 150.).floor() as i32,
        (s.p.z / 150.).floor() as i32,
        0,
    );
    let k = card.map_or((fallback % 7) as usize, |q| q.kind);
    let color = [
        vec3(0.48, 0.17, 0.86),
        vec3(0.04, 0.63, 0.53),
        vec3(0.30, 0.52, 0.07),
        vec3(0.94, 0.17, 0.03),
        vec3(0.03, 0.26, 0.75),
        vec3(0.17, 0.08, 0.42),
        vec3(0.86, 0.46, 0.10),
        vec3(0.95, 0.56, 0.13),
    ][k];
    (color, k, card.is_some())
}

pub(super) fn charted(mut emit: impl FnMut(u64, Vec3, usize)) {
    BOOK.with_borrow(|a| {
        for q in &a.cards {
            emit(q.key, vec3(q.x as f32, -q.depth as f32, q.z as f32), q.kind)
        }
    })
}
pub(super) fn ledger(s: Site) -> (usize, Option<(u64, usize)>) {
    BOOK.with_borrow(|a| (a.cards.len(), selected(a, s).map(|q| (q.key, q.kind))))
}
