// Side chambers use the actual height of each stair landing. Leave the
// transverse stair and the central two metres of the gallery walkable.
fn active(class: usize, hour: f32) -> bool {
    match class {
        7 => (6.0..18.).contains(&hour),
        8 => !(6.0..18.).contains(&hour),
        _ => true,
    }
}
fn chambers(s: temples::Site, camps: &mut Vec<Camp>) {
    let plan = s.plan();
    let first = camps.len();
    for hand in [-1., 1.] {
        let group = world::key(s.salt, 0x5e9ade, hand as i32, 0, 0);
        let x = hand * plan.wing(hand);
        let h = plan.deck(hand);
        let front = group & 1 == 1;
        let z = if front {
            plan.hall + 5.1
        } else {
            plan.hall - 4.85
        };
        let q = if front { 1. } else { -1. };
        let at = |u: f32, v: f32| s.at(x + hand * u, h, z + q * v);
        let p = at(0., 0.);
        let face = s.front * q;
        let mut roster = vec![];
        let frost = group & 4 != 0;
        for (i, (u, v)) in [(-0.64, 1.64), (0.59, -0.14), (-0.25, -2.03)]
            .into_iter()
            .enumerate()
        {
            let t = at(u, v);
            if !camp_room(t + Y * walking::EYE) {
                continue;
            }
            let mut post = spawn(group, if i == 2 { 5 } else { 4 }, i, t);
            post.style = if i == 2 {
                if frost {
                    4
                } else {
                    2
                }
            } else if i == 0 {
                3
            } else {
                0
            };
            roster.push(post);
        }
        if roster.len() < 2 {
            continue;
        }
        let mut props = vec![];
        for (i, (u, v)) in [(1.32, -1.8), (-1.5, -0.3), (1.45, 2.2), (-1.44, 2.94)]
            .into_iter()
            .enumerate()
        {
            let (n, w, y, d) = match (i, frost) {
                (0, true) => (23, 1.2, 1.4, 1.),
                (0, false) => (22, 1.12, 2.69, 1.),
                (1, _) => (28, 0.74, 0.52, 1.1),
                (2, true) => (24, 0.84, 1.74, 0.78),
                (2, false) => (13, 0.7, 1.92, 0.73),
                _ => (27, 0.66, 1.21, 0.59),
            };
            props.push(floor_art(15 + n, at(u, v) - Y * 0.06, face, w, y, d, 0.19));
        }
        camps.push(Camp {
            group,
            twin: None,
            name: if frost {
                "Salt ossuary"
            } else {
                "Chamber of embers"
            },
            class: 9,
            p,
            face,
            roster,
            cache: at(1.23, -3.46),
            props,
            approach: at(0., 3.93),
        });
    }
    if camps.len() == first + 2 {
        camps[first].twin = Some(camps[first + 1].group);
        camps[first + 1].twin = Some(camps[first].group);
    }
}
use crate::island::borough;
pub(in crate::island) use crate::island::borough::life::TRADERS;

include!("town_plan.rs");
include!("town_buildings.rs");

#[derive(Clone, Copy)]
struct Home {
    npc: usize,
    p: Vec3,
    face: Vec3,
    door: Vec3,
    inside: Vec3,
}
impl Home {
    fn draw(self, m: &mut Mesh, c: Camera) {
        let d = self.p.distance(c.eye);
        if d > 43. || (self.p - c.eye).dot(c.dir()) < -2.5 {
            return;
        }
        let facing = if d < 4. {
            flat(c.eye - self.p).normalize_or(self.face)
        } else {
            self.face
        };
        let k = self.npc;
        let h = [1.78, 1.73, 1.91, 1.68, 1.46, 1.96][k] + 0.009 * (c.t * 2.7 + self.p.x).sin();
        model(
            m,
            floor_art(
                [18, 19, 20, 47, 48, 49][k],
                self.p,
                facing,
                [0.99, 0.94, 1.10, 0.79, 1.04, 1.17][k],
                h,
                [0.56, 0.46, 0.63, 0.45, 0.51, 1.26][k],
                0.,
            ),
            d > 10.,
            c.t,
            false,
        );
        glint(
            m,
            self.p + Y * (h + 0.31 + 0.05 * (c.t * 2.7).sin()),
            c.t,
            0.077,
            vec3(0.27, 1.63, 1.04),
        );
    }
}
struct Bounds {
    p: Vec3,
    f: Vec3,
    w: f32,
    d: f32,
    h: f32,
    wall: bool,
}
impl Bounds {
    fn local(&self, p: Vec3) -> Vec3 {
        let delta = p - self.p;
        vec3(delta.dot(Y.cross(self.f)), delta.y, delta.dot(self.f))
    }
    fn blocks(&self, p: Vec3, r: f32) -> bool {
        if self.p.distance_squared(p) > 144. {
            return false;
        }
        let a = self.local(p);
        a.y > -1.48 && a.y < self.h && a.x.abs() < self.w + r && a.z.abs() < self.d + r
    }
    fn slide(&self, c: &mut Camera, old: Vec3) {
        let eye = c.eye;
        if !self.blocks(eye - Y * walking::EYE, 0.235) {
            return;
        }
        let now = self.local(eye);
        let past = self.local(old);
        let x = self.w + 0.235;
        let z = self.d + 0.235;
        // Preserve the along-wall component of walking and combat rolls.
        let (ax, depth) = if past.x.abs() - x > past.z.abs() - z {
            (0, x)
        } else {
            (2, z)
        };
        if past[ax].abs() >= depth {
            let n = if ax == 0 { Y.cross(self.f) } else { self.f };
            c.eye += n * (past[ax].signum() * (depth + 0.0002) - now[ax]);
        } else if now[ax].abs() < past[ax].abs() {
            c.eye.x = old.x;
            c.eye.z = old.z;
        }
    }
}
#[derive(Default)]
struct Towns {
    homes: Vec<Home>,
    lots: Vec<Plot>,
    props: Vec<Prop>,
    blockers: Vec<Bounds>,
    lights: Vec<Vec3>,
    paths: Vec<(Vec3, Vec3, u8)>,
}
impl Towns {
    fn blocks(&self, p: Vec3, r: f32) -> bool {
        self.blockers.iter().any(|b| b.blocks(p, r))
    }
    fn bump(&self, c: &mut Camera, old: Vec3) {
        for b in &self.blockers {
            b.slide(c, old)
        }
    }
    fn prop(&mut self, id: usize, p: Vec3, f: Vec3, w: f32, h: f32, d: f32, solid: f32) {
        self.props.push(floor_art(id, p, f, w, h, d, solid));
        if solid > 0. {
            self.blockers.push(Bounds {
                p,
                f,
                w: w * solid,
                h,
                d: d * solid,
                wall: false,
            });
        }
    }
    fn boundaries(&mut self, q: Plot) {
        let f = q.face;
        for (x, z, w, d) in [
            (-2.51, 0., 0.12, 2.2),
            (2.51, 0., 0.12, 2.2),
            (0., -2.1, 2.58, 0.12),
            (-1.76, 2.10, 0.83, 0.14),
            (1.76, 2.10, 0.83, 0.14),
        ] {
            self.blockers.push(Bounds {
                p: q.at(x, z) - Y * 1.05,
                f,
                w,
                d,
                h: 4.6,
                wall: true,
            });
        }
    }
    fn furnish(&mut self, q: Plot) {
        let Plot {
            p,
            face: f,
            stamp,
            trade: k,
            role,
        } = q;
        let side = Y.cross(f);
        let ledge = |x, z| seat(q.at(x, z));
        self.boundaries(q);
        if k < 6 {
            let mut at = ledge(1.24, 2.74);
            for x in [1.24, -1.24, 0.9, -0.9, 0.] {
                let attempt = ledge(x, 2.74);
                if walking::room(attempt + Y * walking::EYE) {
                    at = attempt;
                    break;
                }
            }
            let mut door = ledge(0., 4.69);
            for (x, z) in [(0., 4.69), (1.18, 4.51), (0., 4.12), (-0.4, 4.27)] {
                let approach = ledge(x, z);
                if walking::room(approach + Y * walking::EYE) && at.distance(approach) < 3.05 {
                    door = approach;
                    break;
                }
            }
            if walking::room(door + Y * walking::EYE) {
                self.homes.push(Home {
                    npc: k,
                    p: at,
                    face: f,
                    door,
                    inside: p,
                });
            }
        }
        let who = if k < 6 { k } else { (stamp % 6) as usize };
        // The central strip is deliberately empty, through the opening to
        // the far wall. Interior furniture never sits across an entry.
        let back = ledge(0., -1.59);
        let (item, w, h, d) = match who {
            0 => (56, 1.94, 2.16, 0.76),
            1 => (50, 1.91, 2.17, 0.67),
            2 => (54, 2.46, 1.82, 0.59),
            3 => (53, 2.15, 2.42, 0.79),
            4 => (57, 2.33, 1.94, 1.07),
            _ => (54, 2.42, 2.14, 0.61),
        };
        self.prop(item, back, f, w, h, d, 0.39);
        let (item, w, h, d) = match who {
            0 => (21, 1.02, 1.03, 1.12),
            1 => (83, 0.99, 1.41, 1.),
            2 => (26, 0.86, 1.07, 0.86),
            3 => (55, 1.75, 1.12, 0.8),
            4 => (63, 0.97, 0.8, 1.),
            _ => (51, 0.7, 1.34, 0.61),
        };
        self.prop(item, ledge(1.68, 0.15), -side, w, h, d, 0.375);
        self.prop(58, ledge(-1.57, -0.18), f, 0.98, 0.86, 1.48, 0.37);
        self.prop(79, ledge(-1.51, 0.94), -f, 0.6, 0.92, 0.52, 0.31);
        self.prop(80, ledge(-1.57, -0.18) + Y * 0.85, f, 0.22, 0.44, 0.21, 0.);
        self.prop(
            81,
            ledge(-1.57, -0.18) + Y * 0.85 + f * 0.41,
            f,
            0.29,
            0.34,
            0.29,
            0.,
        );
        self.prop(
            82,
            q.at(2.33, 0.21) + Y * 1.47,
            -side,
            1.32,
            1.02,
            0.085,
            0.,
        );
        self.prop(52, p + Y * 2.39, f, 0.82, 0.84, 0.82, 0.);
        self.lights.push(p + Y * 2.65);
        let (id, w, h, d) = match who {
            0 => (22, 1.88, 1.42, 1.27),
            1 => (66, 1.04, 0.86, 1.),
            2 => (78, 1.07, 0.78, 0.78),
            3 => (21, 1.23, 1.07, 1.),
            4 => (63, 1.33, 0.95, 1.1),
            _ => (24, 1.14, 1.21, 0.97),
        };
        self.prop(id, ledge(-1.77, 2.74) - Y * 0.08, f, w, h, d, 0.34);
        self.prop(
            72 + [1, 0, 2][role],
            q.at(-2.45, 2.2) - Y * 0.54,
            f,
            0.34,
            3.45,
            0.34,
            0.,
        );
        self.lights.push(q.at(-1.23, 2.66) + Y * 1.79);
    }
    fn plaza(&mut self, t: &Square) {
        let axis = t.axis;
        let cross = Y.cross(axis);
        let n = t.town;
        // The initial survey runs before plant, boulder and ruin colliders
        // are available. Fit each doorway a second time against the loaded
        // world, shifting within the setbacks before giving up a plot.
        let mut tenants = [n, n + 3].into_iter();
        for lot in &t.lots {
            let mut chosen = None;
            for (dx, dz) in [
                (0., 0.),
                (0., 0.56),
                (0., -0.52),
                (-0.28, 0.),
                (0.28, 0.),
                (-0.28, 0.46),
                (0.28, 0.46),
            ] {
                let p = seat(lot.at(dx, dz));
                let candidate = Plot { p, ..*lot };
                if (dx != 0. || dz != 0.)
                    && ![-2.49, 2.49].into_iter().all(|x| {
                        [-2.1, 2.2]
                            .into_iter()
                            .all(|z| grade_ok(candidate.at(x, z), p.y, 1.04))
                    })
                {
                    continue;
                }
                let mut prev = p.y;
                if !(0..=24).all(|i| {
                    let point = seat(candidate.at(0., 4.65 * i as f32 / 24.));
                    let dy = (point.y - prev).abs();
                    prev = point.y;
                    dy < 0.28
                        && point.y > 0.13
                        && !self.blocks(point, 0.235)
                        && walking::room(point + Y * walking::EYE)
                }) {
                    continue;
                }
                if ![-1.25, 1.25].into_iter().all(|x| {
                    [-0.87, 0.8]
                        .into_iter()
                        .all(|z| walking::room(seat(candidate.at(x, z)) + Y * walking::EYE))
                }) {
                    continue;
                }
                chosen = Some(candidate);
                break;
            }
            if let Some(mut q) = chosen {
                q.trade = tenants.next().unwrap_or(usize::MAX);
                self.furnish(q);
                self.lots.push(q)
            }
        }
        // Street lamps belong to the outer side of each approach rather
        // than the middle of the thoroughfare.
        let mut civic = false;
        for (j, (x, z)) in [
            (0., 10.4),
            (0., -10.4),
            (1.53, 3.22),
            (-1.53, -3.22),
            (-1.81, 3.23),
            (1.8, -3.25),
        ]
        .into_iter()
        .enumerate()
        {
            let here = seat(t.p + cross * x + axis * z);
            if !grade_ok(here, t.p.y, 2.1) || self.blocks(here, 0.75) {
                continue;
            }
            let f = if z > 0. { -axis } else { axis };
            if !civic && j < 2 {
                let id = if t.lots[0].stamp % 3 == 0 {
                    [69, 69, 68][n]
                } else {
                    [64, 61, 60][n]
                };
                if grade_ok(here + axis, here.y, 0.48) && grade_ok(here - axis, here.y, 0.48) {
                    self.prop(id, here - Y * 0.12, f, 2.44, 3.13, 2.44, 0.35);
                    civic = true;
                    continue;
                }
            }
            if j < 2 && grade_ok(here + axis, here.y, 0.64) {
                self.prop(67, here - Y * 0.14, f, 2.52, 2.97, 2.17, 0.36);
            } else if j % 2 == 0 {
                self.prop(
                    if n == 1 { 62 } else { 65 },
                    here - Y * 0.12,
                    f,
                    0.86,
                    3.16,
                    1.02,
                    0.19,
                );
                self.lights.push(here + Y * 2.51);
            } else {
                self.prop(66, here - Y * 0.11, f, 1.28, 0.91, 1.21, 0.27);
            }
        }
        // Tower placements have their own ground tests. A narrow street
        // still works when neither end has enough soil for a watch post.
        for z in [-12., 12.] {
            let here = seat(t.p + axis * z + cross * 6.);
            if !grade_ok(here, t.p.y, 2.3)
                || self.blocks(here, 1.7)
                || ![cross, -cross, axis, -axis]
                    .into_iter()
                    .all(|v| grade_ok(here + v * 1.84, here.y, 0.75))
            {
                continue;
            }
            self.prop(
                if n == 1 { 71 } else { 70 },
                here - Y * 0.53,
                -cross,
                4.1,
                8.9,
                4.0,
                0.42,
            );
            break;
        }
        for j in -10..10 {
            let a = seat(t.p + axis * j as f32);
            let b = seat(t.p + axis * (j + 1) as f32);
            if a.y > 0.16 && b.y > 0.16 && (b.y - a.y).abs() < 0.65 {
                self.paths.push((a, b, 3));
            }
        }
    }
    fn draw(&self, m: &mut Mesh, c: Camera) {
        for h in &self.homes {
            h.draw(m, c)
        }
        for &o in &self.props {
            let d = o.p.distance_squared(c.eye);
            let indoors = matches!(o.n,50..=58|79..=83);
            if ((o.p - c.eye).dot(c.dir()) < -3.)
                || d > if indoors {
                    15. * 15.
                } else if matches!(o.n, 70 | 71) {
                    86. * 86.
                } else {
                    40. * 40.
                }
            {
                continue;
            }
            model(
                m,
                o,
                d > if indoors { 6. * 6. } else { 9. * 9. },
                c.t,
                false,
            );
        }
        for &p in &self.lights {
            if c.eye.distance_squared(p) < 27. * 27. && (p - c.eye).dot(c.dir()) > -1. {
                let w = (0.5 + 0.5 * (p.x + 6. * c.t).sin()) * 0.014;
                glint(m, p, c.t, 0.064 + w, vec3(3.85, 1.87, 0.29));
            }
        }
    }
}
fn villages(key: world::Spec, camps: &[Camp]) -> Towns {
    let mut towns = Towns::default();
    if key.generator < 10 {
        return towns;
    }
    let districts = if key.generator >= 12 {
        terrain::districts()
    } else {
        vec![]
    };
    survey(|plan| {
        if key.generator >= 12 {
            plan.trails.waymarks(&mut towns, &districts);
            return;
        }
        for map in &plan.charts {
            let mut paths = map.road.clone();
            if key.generator < 12 {
                let first_home = towns.homes.len();
                let first_lot = towns.lots.len();
                for t in &map.squares {
                    towns.plaza(t)
                }
                // A rock can use the last valid frontage in one market. Give a
                // displaced trader a spare house on this island before leaving.
                for k in 0..6 {
                    if towns.homes[first_home..].iter().any(|h| h.npc == k) {
                        continue;
                    }
                    let mut spare = towns.lots[first_lot..]
                        .iter()
                        .filter(|q| !towns.homes[first_home..].iter().any(|h| h.inside == q.p))
                        .collect::<Vec<_>>();
                    spare.sort_by_key(|q| q.role != k % 3);
                    for q in spare {
                        let door = seat(q.at(0., 4.16));
                        let Some(p) = [1.15, -1.15, 0.86, -0.86]
                            .into_iter()
                            .map(|x| seat(q.at(x, 2.94)))
                            .find(|p| {
                                !towns.blocks(*p, 0.26) && walking::room(*p + Y * walking::EYE)
                            })
                        else {
                            continue;
                        };
                        if walking::room(door + Y * walking::EYE) && !towns.blocks(door, 0.24) {
                            towns.homes.push(Home {
                                npc: k,
                                p,
                                face: q.face,
                                door,
                                inside: q.p,
                            });
                            break;
                        }
                    }
                }
            }
            for camp in camps {
                if camp.p.distance_squared(map.m.o) > map.m.extent().powi(2)
                    || matches!(camp.class, 4 | 5 | 9)
                {
                    continue;
                }
                map.trace(map.index(camp.approach), 1, &mut paths);
            }
            let mut station = 0;
            for (j, &kind) in paths.iter().enumerate() {
                if kind == 0 || map.prev[j] == usize::MAX {
                    continue;
                }
                let a = map.points[j];
                let b = map.points[map.prev[j]];
                if a.y.min(b.y) < 0.04
                    || (a.y - b.y).abs() > 2.15
                    || map
                        .squares
                        .iter()
                        .any(|t| !t.lots.is_empty() && flat(t.p - a).length() < 3.)
                    || districts.iter().any(|d| d.distance((a + b) * 0.5) < 0.)
                {
                    continue;
                }
                if map
                    .squares
                    .iter()
                    .any(|t| t.lots.iter().any(|q| flat(q.p - a).length() < 3.25))
                {
                    continue;
                }
                if station % 12 == 0 {
                    let sign = seat(
                        a + Y.cross(flat(b - a).normalize_or(Vec3::X))
                            * (0.94 + kind as f32 * 0.47),
                    );
                    // Mark trails outside the square. A clear patch beside
                    // a turn may also be the only approach to a doorway.
                    if grade_ok(sign, a.y, 0.58)
                        && districts.iter().all(|d| d.distance(sign) > 2.4)
                        && !towns.blocks(sign, 0.36)
                        && towns
                            .lots
                            .iter()
                            .all(|lot| flat(lot.p - sign).length_squared() > 6. * 6.)
                    {
                        towns.prop(
                            59,
                            sign - Y * 0.12,
                            flat(b - a).normalize_or(Vec3::X),
                            1.43,
                            2.15,
                            1.12,
                            0.17,
                        );
                    }
                }
                station += 1;
                towns.paths.push((a, b, kind));
            }
        }
    });
    if std::env::args().any(|s| s == "--frontier-check") {
        eprintln!(
            "SETTLEMENTS {} buildings {} NPCs {} road segments {}",
            key.seed,
            towns.lots.len(),
            towns.homes.len(),
            towns.paths.len()
        );
        let mut pass = 0;
        for lot in &towns.lots {
            let open = (0..=24).all(|n| {
                let p = seat(lot.at(0., 4.65 * n as f32 / 24.));
                !towns.blocks(p, 0.235) && walking::room(p + Y * walking::EYE)
            });
            if open {
                pass += 1
            } else {
                eprintln!("OBSTRUCTED threshold at {:?}", lot.p)
            }
        }
        eprintln!(
            "DOORS {} {}/{} walkable from street to interior",
            key.seed,
            pass,
            towns.lots.len()
        );
    }
    towns
}
pub(in crate::island) fn merchants() -> Vec<(usize, Vec3, Vec3)> {
    if world::active().generator >= 12 {
        return borough::homes()
            .into_iter()
            .map(|h| (h.role, h.counter, h.door))
            .collect();
    }
    each(|_| ());
    STATE.with_borrow(|a| a.towns.homes.iter().map(|v| (v.npc, v.p, v.door)).collect())
}
pub(in crate::island) fn market_views() -> Vec<(usize, Vec3, Vec3, Vec3)> {
    if world::active().generator >= 12 {
        return borough::homes()
            .into_iter()
            .map(|h| {
                let inside = h.counter + h.face * 1.31 - Y.cross(h.face) * 0.72;
                (h.role, h.door, h.counter + Y * 1.23, inside)
            })
            .collect();
    }
    each(|_| ());
    STATE.with_borrow(|a| {
        a.towns
            .homes
            .iter()
            .map(|v| {
                (
                    v.npc,
                    v.door,
                    v.p + Y * 1.23,
                    seat(v.inside + v.face * 0.44 - Y.cross(v.face) * 0.56),
                )
            })
            .collect()
    })
}
pub(in crate::island) fn roost_hint(eye: Vec3) -> Option<String> {
    let seed = world::active().seed;
    let island = atoll::near(seed, eye.x, eye.z).map(|m| m.id);
    STATE.with_borrow(|state| {
        let roost = state
            .camps
            .iter()
            .filter(|camp| camp.class == 11)
            .min_by_key(|camp| {
                let at = atoll::near(seed, camp.p.x, camp.p.z).map(|m| m.id);
                (at != island, flat(camp.p - eye).length_squared() as u32)
            })?;
        let delta = flat(roost.p - eye);
        let (course, _) = crate::island::atlas::bearing(delta);
        Some(format!(
            "Dragon's roost    {:.0} m  {course}",
            delta.length()
        ))
    })
}
pub(in crate::island) fn vendor(eye: Vec3) -> Option<usize> {
    if world::active().generator >= 12 {
        return borough::life::vendor(eye);
    }
    STATE.with_borrow(|a| {
        a.towns
            .homes
            .iter()
            .filter(|h| {
                (h.p + Y - eye).length_squared() < 3.33 * 3.33
                    && flat(eye - h.p).dot(h.face) > -0.41
            })
            .min_by(|a, b| {
                a.p.distance_squared(eye)
                    .total_cmp(&b.p.distance_squared(eye))
            })
            .map(|h| h.npc)
    })
}
pub(in crate::island) fn next_vendor(c: Camera) -> Option<(Camera, usize)> {
    if world::active().generator >= 12 {
        borough::life::set_clock(c);
        return borough::next(c);
    }
    each(|_| ());
    STATE.with_borrow_mut(|a| {
        let homes = &a.towns.homes;
        if homes.is_empty() {
            return None;
        }
        let i = a.market % homes.len();
        a.market += 1;
        let home = &homes[i];
        Some((visit(c, home.door, home.p + Y * 1.25), home.npc))
    })
}
pub(in crate::island) fn interior_wall(p: Vec3) -> bool {
    STATE.with_borrow(|a| a.towns.blockers.iter().any(|b| b.wall && b.blocks(p, 0.19)))
}
pub(in crate::island) fn streetscape(m: &mut Mesh) {
    each(|_| ());
    if world::active().generator >= 12 {
        borough::streets(|d, blocks| {
            pave_streets(m, d, blocks);
            paved_approach(m, d);
        });
    }
    STATE.with_borrow(|a| {
        for &(p, q, k) in &a.towns.paths {
            roadway(m, p, q, k)
        }
        for &lot in &a.towns.lots {
            house(m, lot)
        }
    })
}
#[cfg(test)]
#[test]
fn duty_change_has_no_overlap() {
    for h in [0., 5.999, 6., 9., 17.999, 18., 23.] {
        assert_ne!(active(7, h), active(8, h));
        assert!(active(6, h) && active(10, h));
    }
}
#[cfg(test)]
#[test]
fn settlement_threshold_clearance_matches_rotated_frontages() {
    for i in 0..32 {
        let a = 0.297 * i as f32;
        let q = Plot {
            p: vec3(104., 5., -18.),
            face: vec3(a.sin(), 0., a.cos()),
            stamp: 0,
            role: 0,
            trade: 0,
        };
        let mut town = Towns::default();
        town.boundaries(q);
        for z in -10..=58 {
            for x in [-0.6, 0., 0.6] {
                assert!(!town.blocks(q.at(x, z as f32 * 0.1), 0.235));
            }
        }
        for (x, z) in [(0., -2.1), (-1.2, 2.1), (1.2, 2.1), (-2.45, 0.), (2.45, 0.)] {
            assert!(town.blocks(q.at(x, z), 0.235));
            assert!(!town.blocks(q.at(x, z) + Y * 5., 0.235));
        }
    }
}
#[cfg(test)]
#[test]
fn settlement_assets_have_valid_near_and_far_meshes() {
    for id in 47..=83 {
        for far in [false, true] {
            let mut mesh = Mesh::default();
            model(
                &mut mesh,
                floor_art(id, Vec3::ZERO, Vec3::X, 2., 3., 1., 0.),
                far,
                0.,
                false,
            );
            assert!(
                !mesh.idx.is_empty() && mesh.idx.len() % 3 == 0,
                "missing mesh {id}"
            );
            assert!(mesh.idx.iter().all(|&j| (j as usize) < mesh.vtx.len()));
            for v in &mesh.vtx {
                assert!(v.p.into_iter().chain(v.n).chain(v.col).all(f32::is_finite));
            }
        }
    }
}
