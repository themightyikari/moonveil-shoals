//! Domestic furnishings. Local Y is up and +Z faces the customer.
//! Cache only bare meshes. A sign's lettering belongs to its individual site.
use super::{
    campart::Art,
    furnish::{Mode, Spec},
    harbor::Site,
    Mesh, Vertex,
};
use glam::{vec3 as v, Vec3};
use std::{f32::consts::TAU, sync::OnceLock};
mod cabinet;
mod dishes;
mod goods;
mod sign;
mod stations;
pub(super) use stations::station;
#[cfg(test)]
mod tests;

pub(super) const TABS: [&str; 8] = [
    "Kitchen",
    "Cottage",
    "Tableware",
    "Cookware",
    "Provisions",
    "Meals",
    "Study",
    "Shop & signs",
];

const START: usize = 344;
const COUNT: usize = 80;

// Half extents in X/Z and full height in Y. The last flag marks clear worktops.
struct Item(&'static str, Vec3, [u32; 4], bool);
const CATALOG: [Item; COUNT] = [
    Item("Trestle table", v(1.12, 0.82, 0.46), [3, 0, 0, 0], true),
    Item("Oak counter", v(0.86, 0.93, 0.39), [3, 0, 0, 0], true),
    Item("Butcher block", v(0.43, 0.86, 0.39), [2, 0, 0, 1], true),
    Item("Dough trough", v(0.84, 0.93, 0.38), [2, 0, 0, 0], false),
    Item("Washstand", v(0.78, 1.06, 0.4), [2, 1, 0, 1], false),
    Item("Pewter dresser", v(0.86, 2.08, 0.4), [4, 1, 0, 1], false),
    Item("Spice drawers", v(0.65, 1.22, 0.32), [3, 0, 0, 1], true),
    Item("Baker’s rack", v(0.76, 1.86, 0.35), [3, 0, 0, 0], false),
    Item("Iron range", v(0.82, 1.42, 0.46), [1, 5, 0, 2], false),
    Item("Copper pot rail", v(0.8, 1.87, 0.35), [2, 0, 0, 2], false),
    Item("Spindle chair", v(0.32, 1.12, 0.34), [2, 0, 0, 0], false),
    Item("Rush stool", v(0.33, 0.5, 0.32), [1, 0, 1, 0], false),
    Item("Cushioned settle", v(1., 1.08, 0.41), [3, 0, 2, 0], false),
    Item("Four-poster bed", v(0.84, 2.2, 1.12), [5, 0, 3, 0], false),
    Item("Cradle", v(0.64, 0.8, 0.4), [2, 0, 1, 0], false),
    Item("Bedside cabinet", v(0.36, 0.68, 0.31), [2, 0, 0, 0], true),
    Item("Linen press", v(0.73, 2.05, 0.39), [4, 0, 1, 1], false),
    Item("Blanket chest", v(0.69, 0.61, 0.34), [2, 0, 0, 1], true),
    Item("Writing table", v(0.9, 0.8, 0.38), [3, 0, 0, 1], true),
    Item("Tidepool vanity", v(0.68, 1.75, 0.37), [3, 0, 0, 1], false),
    Item("Scalloped plate", v(0.18, 0.05, 0.18), [0, 1, 0, 0], false),
    Item("Nested bowls", v(0.17, 0.19, 0.17), [0, 1, 0, 0], false),
    Item("Porcelain cup", v(0.118, 0.119, 0.094), [0, 1, 0, 0], false),
    Item("Horn tankard", v(0.135, 0.2, 0.1), [1, 0, 0, 0], false),
    Item("Glazed pitcher", v(0.2, 0.32, 0.135), [0, 1, 0, 0], false),
    Item("Twin cruets", v(0.185, 0.22, 0.09), [1, 1, 0, 0], false),
    Item("Goblet", v(0.077, 0.224, 0.077), [0, 0, 0, 1], false),
    Item("Cutlery roll", v(0.135, 0.061, 0.165), [0, 0, 1, 1], false),
    Item("Dinner setting", v(0.345, 0.2, 0.22), [1, 1, 0, 1], false),
    Item("Tea service", v(0.385, 0.27, 0.242), [1, 2, 0, 0], false),
    Item("Copper kettle", v(0.27, 0.36, 0.17), [0, 0, 0, 1], false),
    Item(
        "Cast iron skillet",
        v(0.345, 0.10, 0.19),
        [1, 0, 0, 1],
        false,
    ),
    Item("Lidded soup pot", v(0.27, 0.31, 0.184), [0, 0, 0, 1], false),
    Item(
        "Mortar and pestle",
        v(0.176, 0.25, 0.13),
        [0, 1, 0, 0],
        false,
    ),
    Item("Chopping board", v(0.33, 0.098, 0.19), [1, 0, 0, 1], false),
    Item("Rolling pin", v(0.34, 0.096, 0.055), [1, 0, 0, 0], false),
    Item("Utensil crock", v(0.168, 0.415, 0.133), [1, 1, 0, 0], false),
    Item("Baking tin", v(0.215, 0.085, 0.215), [0, 0, 0, 1], false),
    Item("Spice caddy", v(0.285, 0.216, 0.113), [1, 1, 0, 0], false),
    Item("Butter churn", v(0.18, 0.73, 0.18), [1, 0, 1, 0], false),
    Item("Pickle jar", v(0.14, 0.35, 0.14), [0, 1, 1, 0], false),
    Item("Corked wine", v(0.087, 0.35, 0.087), [0, 1, 0, 0], false),
    Item("Rum bottles", v(0.24, 0.34, 0.18), [0, 2, 0, 0], false),
    Item("Flour sack", v(0.2, 0.4, 0.2), [0, 0, 1, 0], false),
    Item("Honey pot", v(0.19, 0.237, 0.13), [1, 1, 0, 0], false),
    Item(
        "Woven fruit bowl",
        v(0.224, 0.258, 0.224),
        [0, 0, 2, 0],
        false,
    ),
    Item("Market carrots", v(0.281, 0.185, 0.17), [0, 0, 1, 0], false),
    Item("Garlic braid", v(0.19, 0.104, 0.14), [0, 0, 1, 0], false),
    Item("Clove oranges", v(0.184, 0.155, 0.184), [0, 0, 1, 0], false),
    Item("Herb planter", v(0.2, 0.4, 0.2), [0, 1, 1, 0], false),
    Item("Fresh loaves", v(0.34, 0.149, 0.21), [1, 0, 1, 0], false),
    Item("Cheese wheel", v(0.2, 0.123, 0.2), [0, 0, 1, 0], false),
    Item("Fish platter", v(0.309, 0.18, 0.228), [0, 1, 1, 0], false),
    Item("Island stew", v(0.164, 0.203, 0.164), [1, 1, 1, 0], false),
    Item("Roast joint", v(0.296, 0.197, 0.226), [1, 0, 1, 0], false),
    Item("Berry pie", v(0.213, 0.129, 0.213), [0, 1, 1, 0], false),
    Item(
        "Breakfast tray",
        v(0.365, 0.184, 0.245),
        [1, 1, 1, 0],
        false,
    ),
    Item(
        "Grilled skewers",
        v(0.32, 0.128, 0.212),
        [1, 0, 1, 0],
        false,
    ),
    Item(
        "Coconut halves",
        v(0.229, 0.145, 0.132),
        [0, 0, 1, 0],
        false,
    ),
    Item("Festival cake", v(0.202, 0.343, 0.202), [0, 1, 2, 0], false),
    Item(
        "Ledger and quill",
        v(0.265, 0.339, 0.164),
        [1, 0, 1, 0],
        false,
    ),
    Item("Stack of books", v(0.22, 0.187, 0.159), [1, 0, 1, 0], false),
    Item(
        "Wax-sealed letters",
        v(0.157, 0.041, 0.112),
        [0, 0, 1, 0],
        false,
    ),
    Item("Bound charts", v(0.261, 0.164, 0.125), [0, 0, 1, 0], false),
    Item("Brass spyglass", v(0.297, 0.23, 0.102), [1, 0, 0, 1], false),
    Item("Sandglass", v(0.101, 0.339, 0.101), [1, 1, 0, 0], false),
    Item(
        "Travelling globe",
        v(0.188, 0.426, 0.187),
        [1, 0, 0, 1],
        false,
    ),
    Item("Candleholder", v(0.101, 0.32, 0.101), [0, 0, 1, 1], false),
    Item("Flower vase", v(0.208, 0.51, 0.208), [0, 1, 1, 0], false),
    Item("Tailor’s basket", v(0.21, 0.286, 0.21), [0, 0, 2, 0], false),
    Item("Market stall", v(1.32, 2.34, 0.78), [5, 0, 3, 0], false),
    Item("Tavern bar", v(1.31, 1.09, 0.416), [4, 0, 0, 1], true),
    Item("Cask on cradle", v(0.6, 1.1, 0.524), [3, 0, 0, 1], false),
    Item(
        "Fishmonger’s tray",
        v(0.875, 1.11, 0.47),
        [3, 0, 1, 0],
        false,
    ),
    Item("Merchant scales", v(0.52, 0.72, 0.23), [1, 1, 0, 1], false),
    Item("Book stall", v(0.79, 1.96, 0.32), [3, 0, 2, 0], false),
    Item("Harbour sign", v(1.09, 1.82, 0.21), [2, 0, 0, 0], false),
    Item("Inn sign", v(0.861, 2.13, 0.21), [2, 0, 0, 1], false),
    Item("Road sign", v(0.97, 1.49, 0.205), [1, 0, 0, 0], false),
    Item(
        "Market chalkboard",
        v(0.754, 1.19, 0.334),
        [1, 1, 0, 0],
        false,
    ),
];

pub(super) fn spec(k: usize) -> Spec {
    let Item(name, dims, cost, surface) = CATALOG[k - START];
    let (mode, help) = match k {
        420..=423 => (Mode::Sign, "Set down a sign and edit its lettering."),
        364..=413 | 418 => (
            Mode::Prop,
            if (384..404).contains(&k) {
                "Decorative food display. Set on a clear worktop."
            } else {
                "Place on a worktop or on the floor."
            },
        ),
        _ if surface => (
            Mode::Furniture,
            "Leave room for a chair. Small objects fit on top.",
        ),
        _ => (
            Mode::Furniture,
            "Decorative furnishing. Turn the front toward the room.",
        ),
    };
    Spec {
        name,
        dims,
        cost,
        mode,
        top: if surface { dims.y } else { 0. },
        help,
    }
}
const O: Vec3 = Vec3::ZERO;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const OAK: f32 = 34.;
const CLOTH: f32 = 35.;
const STONE: f32 = 105.;
const METAL: f32 = 106.;
const WALNUT: Vec3 = v(0.28, 0.123, 0.057);
const TEAK: Vec3 = v(0.5, 0.246, 0.096);
const HONEY: Vec3 = v(0.696, 0.431, 0.203);
const ROPE: Vec3 = v(0.607, 0.412, 0.239);
const BRASS: Vec3 = v(0.83, 0.485, 0.15);
const COPPER: Vec3 = v(0.743, 0.285, 0.104);
const CLAY: Vec3 = v(0.572, 0.197, 0.123);
const IRON: Vec3 = v(0.145, 0.128, 0.136);
const PEWTER: Vec3 = v(0.503, 0.534, 0.545);
const LINEN: Vec3 = v(0.85, 0.749, 0.54);
const IVORY: Vec3 = v(0.95, 0.885, 0.686);
const BLUE: Vec3 = v(0.066, 0.247, 0.37);
const SEA: Vec3 = v(0.083, 0.412, 0.39);
const SAGE: Vec3 = v(0.338, 0.515, 0.157);
const WINE: Vec3 = v(0.55, 0.076, 0.074);

struct Shape(Vec<Vertex>, Vec<u32>);
static CACHE: [OnceLock<Shape>; COUNT] = [const { OnceLock::new() }; COUNT];

fn model(k: usize) -> Shape {
    let mut m = Mesh::default();
    let a = &mut Art {
        m: &mut m,
        fine: true,
    };
    match k {
        344..=363 => cabinet::home(a, k),
        364..=383 => dishes::make(a, k),
        384..=413 => goods::make(a, k),
        414..=419 => cabinet::shop(a, k),
        _ => sign::frame(a, k),
    }
    Shape(m.vtx, m.idx)
}
pub(super) fn draw(m: &mut Mesh, s: Site, text: &str) {
    let Some(cell) = CACHE.get(s.k.wrapping_sub(START)) else {
        return;
    };
    place(m, s, cell.get_or_init(|| model(s.k)), text);
}
fn place(m: &mut Mesh, s: Site, Shape(vtx, idx): &Shape, text: &str) {
    let base = m.vtx.len() as u32;
    m.vtx.extend_from_slice(vtx);
    m.idx.extend(idx.iter().map(|i| i + base));
    if (420..=423).contains(&s.k) {
        sign::paint(&mut Art { m, fine: true }, s.k, text)
    }
    let (right, front) = (s.right(), s.side());
    let turn = |[x, y, z]: [f32; 3]| right * x + Y * y + front * z;
    for vert in &mut m.vtx[base as usize..] {
        vert.p = (s.p + turn(vert.p)).to_array();
        vert.n = turn(vert.n).to_array();
    }
}

fn circle(i: usize, n: usize) -> Vec3 {
    let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
    v(c, 0., s)
}
impl Art<'_> {
    fn slab(&mut self, p: Vec3, size: Vec3, color: Vec3, mat: f32) {
        let b = size * 0.5;
        for (x, y, z) in [
            (X * b.x, Y * b.y, Z * b.z),
            (Y * b.y, Z * b.z, X * b.x),
            (Z * b.z, X * b.x, Y * b.y),
        ] {
            for d in [-1., 1.] {
                let c = p + z * d;
                let u = x * d;
                self.face([c - u - y, c + u - y, c + u + y, c - u + y], color, mat)
            }
        }
    }
    fn round(&mut self, p: Vec3, r: f32, color: Vec3, mat: f32) {
        if r < 0.044 {
            self.bead(p, Y, r, r, color, mat)
        } else {
            let profile: [(f32, f32); 11] = std::array::from_fn(|j| {
                let (s, c) = (0.292 * (j as f32 - 5.)).sin_cos();
                (s * r, c * r)
            });
            self.vessel(p, &profile, color, mat)
        }
    }
    fn band(&mut self, p: Vec3, r: f32, h: f32, col: Vec3, mat: f32) {
        self.vessel(p, &[(0., r), (h, r)], col, mat)
    }
    fn chain(&mut self, p: &[Vec3], r: f32, col: Vec3, mat: f32) {
        for edge in p.windows(2) {
            self.rod(edge[0], edge[1], r, col, mat)
        }
    }
}
