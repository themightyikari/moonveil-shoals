//! Connector measurements exported from the co-developer's section plans.
//! Units are metres in each author's local basis. We use the section
//! proportions and join patterns, then emit the ordinary Shoals recipes.
use super::*;
use std::sync::OnceLock;

#[derive(Debug)]
struct Face {
    side: char,
    centre: Vec3,
    pins: Vec<(f32, f32)>,
}
impl Face {
    fn parse(s: &str) -> Self {
        let (label, coords) = s.split_once('=').unwrap();
        let (offset, list) = coords.split_once(':').unwrap();
        let mut p = offset.split(',').map(|x| x.parse::<f32>().unwrap());
        let centre = vec3(p.next().unwrap(), p.next().unwrap(), p.next().unwrap());
        let pins = list
            .split('/')
            .map(|pair| {
                let (t, y) = pair.split_once(',').unwrap();
                (t.parse().unwrap(), y.parse().unwrap())
            })
            .collect();
        Self {
            side: label.chars().next().unwrap(),
            centre,
            pins,
        }
    }
    // The two outward normals point in opposite directions. Reflect the
    // tangent but never turn a wide base into a wide crown.
    fn accepts(&self, b: &Self) -> bool {
        if self.pins.len() != b.pins.len() || self.pins.len() < 2 {
            return false;
        }
        let mut used = 0u64;
        self.pins.iter().all(|(x, y)| {
            let found = b.pins.iter().enumerate().find(|(i, (u, v))| {
                used & (1u64 << i) == 0 && (x + u).abs() < 0.08 && (y - v).abs() < 0.08
            });
            if let Some((i, _)) = found {
                used |= 1u64 << i;
                true
            } else {
                false
            }
        })
    }
}

// A standalone room, a ridge cap and a wall junction require different
// supports. The local bearing is measured in the drawing's X/Z plane.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum Bearing {
    Joint,
    Ground,
    Floor,
    Cap,
}

#[derive(Debug)]
pub(super) struct Seat {
    pub on: Bearing,
    pub pivot: Vec3,
    pub radians: f32,
}
impl Seat {
    fn parse(field: &str) -> Self {
        let mut values = field.split(',');
        let on = match values.next().unwrap() {
            "ground" => Bearing::Ground,
            "floor" => Bearing::Floor,
            "cap" => Bearing::Cap,
            "joint" => Bearing::Joint,
            other => panic!("Unknown support {other}"),
        };
        let mut coords = values.map(|n| n.parse::<f32>().unwrap());
        let pivot = vec3(
            coords.next().unwrap(),
            coords.next().unwrap(),
            coords.next().unwrap(),
        );
        let radians = coords.next().unwrap().to_radians();
        assert!(pivot.is_finite() && radians.is_finite() && coords.next().is_none());
        Self { on, pivot, radians }
    }
    // Convert the authored reference frame to a player bay, with +Z facing
    // the lane. Subtract the pivot before rotating so offset plans stay put.
    pub fn project(&self, point: Vec3, at: Vec3, turn: u8, scale: f32) -> Vec3 {
        let d = point - self.pivot;
        let (s, c) = self.radians.sin_cos();
        at + rotate(
            vec3(d.x * s - d.z * c, d.y, d.x * c + d.z * s) * scale,
            turn,
        )
    }
}

#[derive(Debug)]
pub(super) struct Section {
    pub id: &'static str,
    pub family: &'static str,
    pub role: &'static str,
    pub width: f32,
    pub depth: f32,
    pub pieces: usize,
    pub joins: Vec<Vec3>,
    pub seat: Seat,
    inventory: &'static str,
    levels: usize,
    faces: Vec<Face>,
}

impl Section {
    pub fn count(&self, name: &str) -> usize {
        self.inventory
            .split(';')
            .filter_map(|p| p.split_once('='))
            .find(|(id, _)| *id == name)
            .and_then(|(_, n)| n.parse().ok())
            .unwrap_or(0)
    }
    pub fn layers(&self) -> usize {
        self.levels.max(1)
    }
    pub fn bays(&self) -> usize {
        (self.width / 4.).round().max(1.) as usize
    }
    pub fn span(&self) -> f32 {
        let mut wide = 0f32;
        for (i, a) in self.joins.iter().enumerate() {
            for b in &self.joins[..i] {
                wide = wide.max((*a - *b).with_y(0.).length());
            }
        }
        if wide < 0.01 {
            self.width
        } else {
            wide
        }
    }
    fn edge(&self, side: char) -> Option<&Face> {
        self.faces.iter().find(|f| f.side == side)
    }
    // A mating face determines the turn and the full translation. In
    // particular the end of stone_stairs is four metres above its foot.
    pub fn attach(&self, side: char, other: &Self, entry: char) -> Option<(Vec3, u8)> {
        let a = self.edge(side)?;
        let b = other.edge(entry)?;
        if !a.accepts(b) {
            return None;
        }
        let index = |s| match s {
            'N' => 0u8,
            'E' => 1,
            'S' => 2,
            'W' => 3,
            _ => unreachable!(),
        };
        let turn = (index(side) + 6 - index(entry)) % 4;
        Some((a.centre - rotate(b.centre, turn), turn))
    }
    pub fn fits(&self, side: char, other: &Self, entry: char) -> bool {
        self.attach(side, other, entry).is_some()
    }
    pub(super) fn mates(&self, next: &Self) -> bool {
        self.fits('E', next, 'W')
    }
    fn run(&self) -> Option<f32> {
        self.edge('W').zip(self.edge('E')).and_then(|(a, b)| {
            let d = b.centre - a.centre;
            (d.y.abs() < 0.08 && d.z.abs() < 0.08).then_some(d.x.abs())
        })
    }
    fn slope(&self) -> f32 {
        let mut h = 0f32;
        for a in &self.joins {
            for b in &self.joins {
                h = h.max(a.y - b.y)
            }
        }
        h / self.width
    }
}
fn catalog() -> &'static BTreeMap<&'static str, Section> {
    static BOOK: OnceLock<BTreeMap<&str, Section>> = OnceLock::new();
    BOOK.get_or_init(|| {
        include_str!("sections.tsv")
            .lines()
            .skip(1)
            .map(|line| {
                let v: Vec<_> = line.split('\t').collect();
                let num = |k: usize| v[k].parse::<f32>().unwrap();
                assert!(
                    num(4) > 0. && num(5) > 0. && num(6) > 0. && num(7).is_finite(),
                    "Invalid section measurements for {}",
                    v[0]
                );
                let joins: Vec<_> = v[9]
                    .split(';')
                    .filter(|t| !t.is_empty())
                    .map(|t| {
                        let mut n = t.split(',').map(|s| s.parse::<f32>().unwrap());
                        vec3(n.next().unwrap(), n.next().unwrap(), n.next().unwrap())
                    })
                    .collect();
                assert_eq!(joins.len(), v[3].parse::<usize>().unwrap(), "{}", v[0]);
                (
                    v[0],
                    Section {
                        id: v[0],
                        family: v[1],
                        pieces: v[2].parse().unwrap(),
                        width: num(4),
                        depth: num(5),
                        joins,
                        role: v[10],
                        inventory: v[11],
                        seat: Seat::parse(v[19]),
                        faces: v[16]
                            .split(';')
                            .chain(v[18].split(';'))
                            .filter(|t| !t.is_empty())
                            .map(Face::parse)
                            .collect(),
                        levels: v[13].split(',').filter(|s| !s.is_empty()).count(),
                    },
                )
            })
            .collect()
    })
}
pub(super) fn section(id: &str) -> &'static Section {
    &catalog()[id]
}

// Find a single transition with compatible connectors on both ends.
pub(super) fn bridge(left: &str, out: char, right: &str, input: char) -> Option<&'static Section> {
    let (a, b) = (section(left), section(right));
    if a.fits(out, b, input) {
        return None;
    }
    catalog()
        .values()
        .filter(|s| s.role == "transition" && a.fits(out, s, 'W') && s.fits('E', b, input))
        .min_by_key(|s| s.pieces)
}

// A run closes on its first section at a corner. Reject splices with mismatched
// socket elevations or different jamb depths before spending a single piece.
pub(super) fn row(
    p: &Plan,
    salt: u64,
    base: &str,
    choices: &[&str],
    length: usize,
) -> Vec<&'static Section> {
    let first = section(base);
    let mut prev = first;
    let mut run = Vec::with_capacity(length);
    for i in 0..length {
        let pool: Vec<_> = choices
            .iter()
            .copied()
            .map(section)
            .filter(|s| {
                s.run()
                    .zip(first.run())
                    .is_some_and(|(a, b)| (a - b).abs() < 0.05)
                    && s.family == first.family
                    && prev.mates(s)
                    && s.mates(first)
            })
            .collect();
        let piece = if pool.is_empty() {
            first
        } else {
            pool[p.choose(salt + i as u64, &(0..pool.len()).collect::<Vec<_>>())]
        };
        run.push(piece);
        prev = piece;
    }
    run
}

// Match the panel rise to its support before choosing a native full ridge.
pub(super) fn slope_pair(steep: bool) -> (usize, usize) {
    let (panel, a, b) = if steep {
        ("tar_roof_45", "45_support_a", "45_support_b")
    } else {
        ("tar_26", "26_support_a", "26_support_b")
    };
    let slope = section(panel).slope();
    for support in [a, b] {
        debug_assert!((section(support).slope() - slope).abs() < 0.01);
    }
    if slope > 0.75 {
        (514, 523)
    } else {
        (504, 513)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revised_joins_share_real_world_points_even_on_returns_and_stairs() {
        for (a, f, b, g) in [
            ("4_stack", 'E', "4stack", 'W'),
            ("4stack", 'S', "4_stack", 'N'),
            ("big_stone_floor", 'S', "black_marble_floor", 'N'),
            ("black_marble_floor", 'E', "big_stone_floor", 'W'),
            ("castle_topper", 'E', "castle_topper", 'W'),
            ("castlewall_corner_90", 'S', "castle_wall_inside_90", 'N'),
            ("stone_stairs", 'W', "stone_stairs", 'E'),
            ("stone_window", 'E', "stone_window", 'W'),
            ("wall_interior_t", 'W', "wall_interior_arch_crossing", 'N'),
        ] {
            let (left, right) = (section(a), section(b));
            let (offset, turn) = left
                .attach(f, right, g)
                .unwrap_or_else(|| panic!("{a} {b}"));
            for t in 0..4 {
                let src = rotate(left.edge(f).unwrap().centre, t);
                let dst = rotate(offset, t) + rotate(right.edge(g).unwrap().centre, (t + turn) % 4);
                assert!(src.distance(dst) < 0.001, "{a} {b}");
            }
            if a == "stone_stairs" {
                assert_eq!(offset, vec3(-8., 4., 0.));
            }
        }
        assert!(!section("4stack").mates(section("stone_window")));
    }
    #[test]
    fn all_source_designs_have_a_joint_or_an_oriented_seat() {
        let mut loose = 0;
        for s in catalog().values() {
            if s.seat.on == Bearing::Joint {
                assert!(
                    catalog()
                        .values()
                        .any(|b| s.faces.iter().any(|f| b.faces.iter().any(|g| f.accepts(g)))),
                    "{}",
                    s.id
                );
                continue;
            }
            loose += 1;
            let (sin, cos) = s.seat.radians.sin_cos();
            let d = vec3(cos, 0., sin);
            for r in 0..4 {
                let here = vec3(12., -4.5, 18.);
                assert_eq!(s.seat.project(s.seat.pivot, here, r, 0.8), here);
                assert!(
                    s.seat
                        .project(s.seat.pivot + d, here, r, 0.8)
                        .distance(here + rotate(Vec3::Z * 0.8, r))
                        < 0.0001
                );
            }
        }
        assert_eq!(loose, 7);
    }
    #[test]
    fn every_section_and_authored_socket_survived_compilation() {
        let c = catalog();
        assert_eq!(c.len(), 78);
        assert_eq!(c.values().map(|m| m.pieces).sum::<usize>(), 4117);
        assert_eq!(c.values().map(|m| m.joins.len()).sum::<usize>(), 460);
        for s in c.values() {
            assert!(s.joins.iter().all(|p| p.is_finite()));
            assert!(s.faces.iter().all(|f| (2..=64).contains(&f.pins.len())));
        }
        assert!(section("wall1").mates(section("window1")));
        assert!(section("window2").mates(section("wall1")));
        assert!(section("nice_door").mates(section("nice_wall")));
        assert!(!section("nice_door").mates(section("window2")));
        assert!(!section("wall_transition").mates(section("wall_transition")));
        assert_eq!(slope_pair(true), (514, 523));
        assert_eq!(slope_pair(false), (504, 513));
        assert_eq!(section("deathring").joins.len(), 0);
        assert_eq!(c.values().map(|s| s.faces.len()).sum::<usize>(), 163);
        assert_eq!(
            bridge("castlewall1", 'E', "wall_demister_towwer", 'W')
                .unwrap()
                .id,
            "wall_transition"
        );
        assert!(section("wall_shift_2").fits('E', section("wall_single"), 'S'));
        assert!(!section("wall_shift_2_alt").fits('E', section("wall_single"), 'S'));
        assert!(section("castle_gate_lrg").mates(section("castle_wall_staris")));
        assert!(section("tar_26").fits('N', section("tar_corner_26"), 'E'));
        assert!(!section("tar_26").fits('N', section("tar_corner_45"), 'E'));
    }
}
