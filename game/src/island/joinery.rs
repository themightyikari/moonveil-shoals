//! Building stock for the expanded Plans catalog. All models are assembled
//! in metres about the bottom centre of a site. A full bay is 3.2 by 2.5 m.
use super::{
    furnish::{Mode, Spec},
    harbor::Site,
    vec3, Mesh, Vec3,
};
mod forms;
mod openings;
mod roof;
mod stonework;
mod surfaces;
use forms::*;
#[cfg(test)]
mod tests;

pub(super) const TABS: [&str; 12] = [
    "Doors",
    "Full walls",
    "Windows",
    "Arches",
    "Battlements",
    "Pillars",
    "Beams",
    "Floors",
    "Roof 26 deg",
    "Roof 45 deg",
    "Metalwork",
    "Half walls",
];
const FIRST: usize = 424;
const BAY: f32 = 1.6;
const HIGH: f32 = 2.5;

// Names and costs are indexed by permanent plan ID. Geometry dimensions below
// also drive snap heights, clearances and picking in the construction tool.
#[rustfmt::skip]
const PLANS: [(&str, [u32;4]); 120] = [
    ("Cottage door",    [3,0,0,0]), ("Dutch door",      [4,0,0,0]),
    ("Teak lattice door",[4,0,1,0]), ("Oak banded door", [5,0,0,1]),
    ("Painted hall door",[4,0,2,0]), ("Carved double door",[6,0,0,1]),
    ("Oak yard gates",   [7,0,0,1]), ("Prison gate",    [0,3,0,3]),
    ("Fortress doors",   [6,4,0,2]), ("Portcullis",     [1,5,0,4]),

    ("Pine board wall",  [2,0,0,0]), ("Finewood panel", [4,0,0,0]),
    ("Oak half timber",  [3,2,0,0]), ("Ashwood planks", [4,0,0,0]),
    ("Reed weave wall",  [1,0,3,0]), ("Limewash wall",  [2,2,0,0]),
    ("Fieldstone wall",  [0,4,0,0]), ("Ashlar wall",     [0,6,0,0]),
    ("Brick bond wall",  [0,5,0,0]), ("Basalt curtain",  [0,7,0,0]),

    ("Cottage casement", [3,0,0,0]), ("Teak shutters",  [4,0,0,0]),
    ("Diamond window",   [3,0,0,1]), ("Oak transom",     [3,2,0,0]),
    ("Reed screen",      [2,0,2,0]), ("Market awning",   [3,0,3,0]),
    ("Chapel lancet",    [0,5,0,1]), ("Rose window",     [0,6,0,1]),
    ("Brick casement",   [1,4,0,0]), ("Bunker slit",     [0,5,0,0]),

    ("Oak gallery arch", [4,0,0,0]), ("Lattice arch",    [4,0,1,0]),
    ("Stone arcade",     [0,4,0,0]), ("Brick arcade",    [0,5,0,0]),
    ("Abbey arch",       [0,6,0,0]), ("Basalt portal",   [0,7,0,0]),
    ("Gilded portal",    [1,6,0,1]), ("Market colonnade",[2,3,0,0]),
    ("Rough stone arch", [0,4,0,0]), ("Aqueduct span",   [0,7,0,0]),

    ("Crenellations",    [0,4,0,0]), ("Brick parapet",  [0,4,0,0]),
    ("Basalt merlons",   [0,5,0,0]), ("Arrow loop",      [0,5,0,0]),
    ("Cross loop",       [0,6,0,0]), ("Twin loopholes",  [0,6,0,0]),
    ("Hoarding screen",  [4,0,0,0]), ("Oak mantlet",     [4,0,0,1]),
    ("Corbel course",    [0,4,0,0]), ("Stone balustrade",[0,5,0,0]),

    ("Oak pillar",       [2,0,0,0]), ("Teak pier",       [3,0,0,0]),
    ("Ashwood pier",     [3,0,0,1]), ("Reed bundle",     [1,0,2,0]),
    ("Rustic pier",      [0,3,0,0]), ("Brick pillar",    [0,3,0,0]),
    ("Fluted column",    [0,5,0,0]), ("Marble column",   [0,5,0,0]),
    ("Basalt obelisk",   [0,5,0,1]), ("Clustered shaft", [0,6,0,0]),

    ("Short oak beam",   [1,0,0,0]), ("Oak tie beam",    [2,0,0,0]),
    ("Short teak beam",  [2,0,0,0]), ("Teak lintel",     [3,0,0,0]),
    ("Ashwood tie",      [3,0,0,1]), ("Stone lintel",    [0,3,0,0]),
    ("Basalt lintel",    [0,4,0,0]), ("Gilt cornice",    [1,2,0,1]),
    ("Stone stringer",   [0,2,0,0]), ("Reed tie beam",   [1,0,1,0]),

    ("Pine floor",       [3,0,0,0]), ("Teak parquet",    [5,0,0,0]),
    ("Oak hall floor",   [4,0,0,0]), ("Ashwood floor",   [4,0,0,0]),
    ("Reed mat floor",   [2,0,2,0]), ("Brick paving",    [0,4,0,0]),
    ("Rough flagstones", [0,4,0,0]), ("Marble paving",   [0,6,0,0]),
    ("Basalt paving",    [0,6,0,0]), ("Star mosaic",     [0,7,0,0]),

    ("Thatch 26",        [2,0,3,0]), ("Cedar shake 26",  [4,0,0,0]),
    ("Clay tile 26",     [2,3,0,0]), ("Slate roof 26",   [2,4,0,0]),
    ("Copper roof 26",   [2,0,0,2]), ("Hip roof 26",     [4,0,0,0]),
    ("Inner corner 26",  [4,0,0,0]), ("Outer corner 26", [4,0,0,0]),
    ("Lean roof 26",     [2,0,0,0]), ("Gable end 26",    [2,0,0,0]),

    ("Thatch 45",        [3,0,4,0]), ("Cedar shake 45",  [5,0,0,0]),
    ("Clay tile 45",     [3,4,0,0]), ("Slate roof 45",   [3,5,0,0]),
    ("Copper roof 45",   [3,0,0,3]), ("Hip roof 45",     [5,0,0,0]),
    ("Inner corner 45",  [5,0,0,0]), ("Outer corner 45", [5,0,0,0]),
    ("Lean roof 45",     [3,0,0,0]), ("Gable end 45",    [3,0,0,0]),

    ("Forge grate",      [0,0,0,3]), ("Drain lattice",   [0,0,0,2]),
    ("Cell bars",        [0,1,0,3]), ("Iron fence",      [0,0,0,2]),
    ("Garden scrolls",   [0,0,0,2]), ("Riveted plate",   [0,0,0,4]),
    ("Iron gate",        [0,0,0,3]), ("Iron column",     [0,1,0,2]),
    ("Iron I-beam",      [0,0,0,2]), ("Bronze railing",  [0,0,0,2]),

    ("Low pine wall",    [1,0,0,0]), ("Low panel",       [2,0,0,0]),
    ("Low half timber",  [2,1,0,0]), ("Low ashwood",     [2,0,0,0]),
    ("Low reed wall",    [1,0,1,0]), ("Low limewash",    [1,1,0,0]),
    ("Low fieldstone",   [0,2,0,0]), ("Low ashlar",      [0,3,0,0]),
    ("Low brick",        [0,3,0,0]), ("Low basalt",      [0,4,0,0]),
];

pub(super) fn spec(k: usize) -> Spec {
    use Mode::*;
    let id = k - FIRST;
    let (name, cost) = PLANS[id];
    let t = id % 10;
    let (mode, w, h, d, top, help) = match id / 10 {
        0 => (
            Door,
            BAY,
            HIGH,
            0.22,
            [0.59, 0.65, 0.69, 0.72, 0.77, 0.95, 1.24, 0.73, 1.12, 1.2][t],
            if t == 9 {
                "Interact to raise the portcullis. Leave space above the opening."
            } else {
                "Leave space in front for the hinges. Interact to open or close."
            },
        ),
        1 | 11 => (
            Wall,
            BAY,
            if id >= 110 { 1.25 } else { HIGH },
            if t >= 6 { 0.18 } else { 0.14 },
            0.,
            "Align the wall with an outer edge. Rotate to face the trim outwards.",
        ),
        2 => (
            Wall,
            BAY,
            HIGH,
            if t == 5 { 0.36 } else { 0.21 },
            0.,
            "Set the sill toward the street or courtyard. Rotate for the outside face.",
        ),
        3 => (
            Arch,
            BAY,
            HIGH,
            0.26,
            [1.21, 1.09, 1.07, 1.09, 0.86, 0.97, 0.96, 1.20, 1.02, 1.25][t],
            "Carry the next storey over a clear passage. Line up adjacent arches for an arcade.",
        ),
        4 => (
            Wall,
            BAY,
            [1.27, 1.27, 1.27, HIGH, HIGH, HIGH, HIGH, 1.5, 0.56, 1.12][t],
            0.21,
            0.,
            "Fit along a defensive walk. Rotate to put the outer face towards the approach.",
        ),
        5 => (
            Column,
            0.32,
            HIGH,
            0.32,
            HIGH,
            "Place a full storey support. Its capital carries a beam or floor.",
        ),
        6 => (
            Beam,
            if matches!(t, 0 | 2 | 8) { 0.8 } else { BAY },
            0.24,
            0.14,
            0.24,
            "Run between supports. The top face can carry another piece.",
        ),
        7 => (
            Floor,
            BAY,
            0.16,
            BAY,
            0.16,
            "Aim at the edge to extend a floor or the center of a framed bay to build upstairs.",
        ),
        8 | 9 => {
            let rise = if id < 90 { 0.8 } else { 1.6 };
            (
                Roof,
                if t == 8 { 0.8 } else { BAY },
                rise + 0.20,
                if t == 9 { 0.12 } else { BAY },
                0.,
                match t {
                    5 => "Cap a square tower or pavilion. The four faces meet at one apex.",
                    6 => "Cover a re-entrant corner. Turn until the valley meets both eaves.",
                    7 => "Turn an outside corner. Align the hip with the two low edges.",
                    8 => "Cover a half bay. Rotate the low edge away from the wall.",
                    9 => "Close the triangle beneath a sloped roof. Align with the high end.",
                    _ => "Set on the wall tops. Turn to align the ridge with the next bay.",
                },
            )
        }
        10 => match t {
            0 | 1 => (
                Floor,
                BAY,
                0.16,
                BAY,
                0.16,
                "Use over a shaft or open water. The grating is safe to walk on.",
            ),
            6 => (
                Door,
                BAY,
                HIGH,
                0.22,
                1.12,
                "A pair of hinged iron gates. Leave space for both leaves.",
            ),
            7 => (
                Column,
                0.32,
                HIGH,
                0.32,
                HIGH,
                "A flanged iron pillar. Line it up beneath a beam.",
            ),
            8 => (
                Beam,
                BAY,
                0.24,
                0.14,
                0.24,
                "Run a riveted iron beam between piers.",
            ),
            _ => (
                Wall,
                BAY,
                match t {
                    3 | 4 => 1.35,
                    9 => 1.08,
                    _ => HIGH,
                },
                0.15,
                0.,
                "Align with the edge of a bay. Rotate to face the street.",
            ),
        },
        _ => unreachable!(),
    };
    Spec {
        name,
        dims: vec3(w, h, d),
        cost,
        mode,
        top,
        help,
    }
}
pub(super) fn draw(m: &mut Mesh, s: Site, open: bool) {
    let id = s.k - FIRST;
    let a = spec(s.k);
    let mut yard = Yard::new(m, s);
    let t = id % 10;
    match id / 10 {
        0 => yard.door(t, a.top, open),
        1 | 11 => yard.wall(t, a.dims.y),
        2 => yard.window(t),
        3 => yard.arcade(t, a.top),
        4 => yard.defence(t, a.dims.y),
        5 => yard.pillar(t),
        6 => yard.beam(t, a.dims.x),
        7 => yard.floor(t),
        8 | 9 => yard.roof(t, id >= 90),
        10 => match t {
            0 | 1 => yard.grating(t),
            6 => yard.door(10, a.top, open),
            7 => yard.pillar(10),
            8 => yard.beam(10, BAY),
            _ => yard.fence(t, a.dims.y),
        },
        _ => unreachable!(),
    }
}

/// Skirt an existing pile with alternating headers and basalt courses.
/// The datum is the underside of the building and the toe reaches the bed.
pub(super) fn pier_base(m: &mut Mesh, p: Vec3, height: f32) {
    if !height.is_finite() || height <= 0. {
        return;
    }
    let mut yard = Yard::new(
        m,
        Site {
            k: FIRST,
            p,
            rot: 0,
        },
    );
    let cap = (height * 0.22).min(0.124);
    let depth = height - cap * 2.;
    let count = (depth / 0.252).round().max(1.) as usize;
    let course = depth / count as f32;
    let toe = -height;
    // A continuous core keeps timber and daylight out of every mortar joint.
    yard.post(0., 0., toe + cap * 0.5, -cap * 0.5, 0.511, 0.511, MORTAR);
    for (base, finish) in [(toe, BASALT), (-cap, STONE)] {
        yard.post(0., 0., base, base + cap, 0.66, 0.66, finish);
    }
    for i in 0..count {
        let bottom = toe + cap + i as f32 * course;
        let joint = (course * 0.035).min(0.006);
        let l = bottom + joint;
        let h = bottom + course - joint;
        let width = if i == 0 { 0.594 } else { 0.565 };
        yard.post(
            0.,
            0.,
            l,
            h,
            width,
            width,
            BASALT.lit(if i % 2 == 0 { 1.21 } else { 1. }),
        );
        // Turn the long face of each quoin between courses to bind the corners.
        let (w, d) = if i % 2 == 0 {
            (0.218, 0.153)
        } else {
            (0.153, 0.218)
        };
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                let colour = if i % 3 == 1 { STONE.lit(0.76) } else { STONE };
                yard.post(
                    x * (0.308 - w * 0.5),
                    z * (0.308 - d * 0.5),
                    l,
                    h,
                    w,
                    d,
                    colour,
                );
            }
        }
    }
    if height >= 0.58 {
        for y in [toe + cap + 0.019, -cap - 0.019] {
            yard.post(0., 0., y - 0.023, y + 0.023, 0.633, 0.633, IRON);
            for s in [-1., 1.] {
                for n in [X * s, Z * s] {
                    for dx in [-0.208, 0.208] {
                        yard.boss(n * 0.319 + Y * y + Y.cross(n) * dx, n, 0.017, STEEL);
                    }
                }
            }
        }
    }
}

/// The stone stair has four courses in the source. Subdivide each into
/// player strides while keeping the open space beneath the flight clear.
pub(super) fn stone_flight(m:&mut Mesh,s:Site,courses:usize) {
    use super::furnish::{FIRST_TREAD, RISE, RUN, TREADS, stair_height};
    let mut yard=Yard::new(m,s);
    let per=TREADS/courses;
    for j in 0..TREADS{
        let z=FIRST_TREAD-j as f32*RUN;
        let top=(j+1) as f32*RISE;
        let rock=if (j/per)%2==0 {STONE}else{BASALT.lit(1.56)};
        yard.slab(0.,top-0.071,z,1.016,0.142,RUN-0.003,rock);
        yard.slab(0.,top-0.149,z-0.017,0.902,0.056,RUN,MORTAR);
        yard.slab(0.,top-0.023,z+0.067,1.02,0.046,0.025,MARBLE);
    }
    let heel=|x,z|vec3(x,stair_height(z)-0.209,z);
    for i in 0..courses {
        let a=1.19-2.38*i as f32/courses as f32;
        let b=a-2.38/courses as f32;
        for x in [-0.39,0.39]{
            yard.stock(heel(x,a),heel(x,b),X*0.104,Y*0.101,0.011,BASALT);
            yard.slab(x,stair_height(a)-0.206,a,0.219,0.23,0.042,IRON);
        }
    }
}

/// The walk surface is the datum of each tread. The last one is flush with
/// the gallery at 2.66 m. Keep the sides low to allow dismounting either way.
pub(super) fn gallery_ladder(m: &mut Mesh, s: Site) {
    let mut yard = Yard::new(m, s);
    use super::furnish::{stair_height as top, FIRST_TREAD, RISE, RUN, TREADS};
    let heel = |x: f32, z: f32| vec3(x, top(z) - 0.137, z);
    for side in [-1., 1.] {
        let x = side * 0.402;
        // The stock's vertical section keeps its upper edge under the tread
        // nosing, even on this steep flight.
        yard.stock(
            heel(x, 1.24),
            heel(x, -1.22),
            X * 0.061,
            Y * 0.072,
            0.011,
            ASH,
        );
        for z in [1.15, -1.15] {
            let h = top(z) - 0.128;
            yard.post(x, z, -1.35, h, 0.135, 0.136, OAK);
            for y in [-1.24, -0.188, h - 0.072] {
                yard.slab(x, y, z, 0.161, 0.083, 0.159, IRON);
                yard.boss(vec3(x + side * 0.081, y, z), X * side, 0.022, BRASS)
            }
        }
        yard.rod(vec3(x, 0.023, 1.12), vec3(x, 1.616, -1.15), 0.085, TEAK);
        yard.rod(vec3(x, -1.241, -1.15), vec3(x, -0.13, 1.15), 0.085, OAK);
        yard.rod(vec3(x, -0.132, -1.15), vec3(x, -1.242, 1.15), 0.085, OAK);
    }
    for z in [1.15, -1.15] {
        yard.rail(-0.418, 0.418, -0.206, z, 0.12, 0.089, OAK);
        yard.rod(vec3(-0.396, -1.211, z), vec3(0.396, -0.185, z), 0.079, ASH);
    }
    for j in 0..TREADS {
        let z = FIRST_TREAD - j as f32 * RUN;
        let y = (j + 1) as f32 * RISE;
        yard.rail(
            -0.51,
            0.51,
            y - 0.039,
            z,
            0.078,
            RUN,
            if j % 4 == 1 { TEAK } else { PINE },
        );
        for side in [-1., 1.] {
            let x = side * 0.402;
            yard.slab(x, y - 0.057, z, 0.094, 0.077, RUN + 0.006, IRON);
            yard.boss(vec3(x, y - 0.046, z + RUN * 0.5 + 0.004), Z, 0.018, BRASS);
        }
    }
}
