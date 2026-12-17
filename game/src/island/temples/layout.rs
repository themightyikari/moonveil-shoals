//! Local foot coordinates are shared by the mason, map and walking probes.
//! Every transverse path changes level only at an actual run of stairs.
use super::*;

#[derive(Copy, Clone, Debug)]
pub(in crate::island) struct Plan {
    pub hall: f32,
    pub choir: f32,
    pub throne: f32,
    pub light: f32,
    pub dark: f32,
    pub wide: f32,
    pub narrow: f32,
    pub hand: f32,
    pub phase: f32,
}
impl Plan {
    pub fn wing(self, q: f32) -> f32 {
        if q == self.hand {
            self.wide
        } else {
            self.narrow
        }
    }
    pub fn deck(self, q: f32) -> f32 {
        if q == self.hand {
            self.light
        } else {
            self.dark
        }
    }
    pub fn stair(self, q: f32, z: f32) -> (Vec3, Vec3) {
        let front = z == Self::FOYER;
        let x = if front { 9.15 } else { 5.45 };
        let y = if z == self.choir { self.throne } else { 0. };
        (
            vec3(q * x, y, z),
            vec3(q * (self.wing(q) - 2.), self.deck(q), z),
        )
    }
    pub const FOYER: f32 = -16.45;
    pub fn spine(self) -> (Vec3, Vec3) {
        (
            vec3(0., 0., self.hall - 4.5),
            vec3(0., self.throne, self.choir + 3.1),
        )
    }
}
impl Site {
    pub(in crate::island) fn plan(self) -> Plan {
        use crate::util::Rng;
        let mut g = Rng::new(world::mix(self.salt ^ 0x726f74756e6461));
        let hall = -g.range(26.55, 29.1);
        let choir = hall - g.range(10.45, 11.45);
        Plan {
            hall,
            choir,
            throne: 0.16 * (7 + g.below(4)) as f32,
            light: 0.16 * (14 + g.below(5)) as f32,
            dark: -0.16 * (8 + g.below(4)) as f32,
            wide: g.range(16.15, 17.33),
            narrow: g.range(15.75, 17.27),
            hand: self.side,
            phase: g.range(0., std::f32::consts::TAU),
        }
    }
    pub(in crate::island) fn chambers(self) -> Vec<(&'static str, Vec3, f32)> {
        let p = self.plan();
        vec![
            ("Landing", vec3(0., 0., 13.), 4.),
            (self.name(), vec3(0., 0., 0.), 5.4),
            ("Crossing", vec3(0., 0., Plan::FOYER), 2.2),
            ("High gallery", vec3(p.hand * p.wide, p.light, p.hall), 3.5),
            ("Tidal crypt", vec3(-p.hand * p.narrow, p.dark, p.hall), 3.5),
            (
                ["Orrery", "Sun court", "Star well"][self.kind],
                vec3(0., 0., p.hall),
                4.6,
            ),
            (
                ["The Ephemeris", "Twin suns", "Lighthouse"][self.kind],
                vec3(0., p.throne, p.choir),
                3.7,
            ),
        ]
    }
    pub(in crate::island) fn walks(self) -> Vec<Vec<Vec3>> {
        let p = self.plan();
        let entrance = vec3(0., 0., -8.95);
        let door = |q: f32| vec3(7.6 * q, 0., entrance.z);
        let elbow = |q: f32| vec3(7.6 * q, 0., Plan::FOYER);
        let branch = |q: f32, z: f32| vec3(q * p.wing(q), p.deck(q), z);
        let vestibule = vec3(0., 0., Plan::FOYER);
        let heart = vec3(0., 0., p.hall);
        let shrine = vec3(0., p.throne, p.choir);
        let mut paths = Vec::new();
        // Each circuit starts at the old altar. Traversal of each branch is
        // reversible. The outer ring tests both transverse stairs from below.
        for q in [p.hand, -p.hand] {
            let via_shrine = q != p.hand;
            let z = if via_shrine { p.choir } else { p.hall };
            let (a, b) = p.stair(q, Plan::FOYER);
            let (d, c) = p.stair(q, z);
            let mut route = vec![
                entrance,
                door(q),
                elbow(q),
                a,
                b,
                branch(q, Plan::FOYER),
                branch(q, p.hall),
            ];
            if via_shrine {
                route.push(branch(q, z));
            }
            route.extend([c, d]);
            if via_shrine {
                let (e, f) = p.spine();
                route.extend([shrine, f, e]);
            }
            route.extend([heart, vestibule, elbow(-q), door(-q), entrance]);
            paths.push(route)
        }
        let mut route = vec![entrance, door(p.hand), elbow(p.hand), vestibule, heart];
        for q in [p.hand, -p.hand] {
            let (from, to) = if q == p.hand {
                (p.hall, p.choir)
            } else {
                (p.choir, p.hall)
            };
            let (a, b) = p.stair(q, from);
            let (d, c) = p.stair(q, to);
            route.extend([
                a,
                b,
                branch(q, from),
                branch(q, to),
                c,
                d,
                if q == p.hand { shrine } else { heart },
            ]);
        }
        route.extend([vestibule, elbow(-p.hand), door(-p.hand), entrance]);
        paths.push(route);
        paths
    }
    pub(in crate::island) fn tour(self) -> Vec<(&'static str, Vec3, Vec3)> {
        let p = self.plan();
        let x = p.hand * p.wide;
        let y = -p.hand * p.narrow;
        vec![
            (
                "threshold",
                vec3(7.6 * p.hand, 1.62, -10.),
                vec3(9.15 * p.hand, 1.81, Plan::FOYER),
            ),
            (
                "rotunda",
                vec3(0., 1.64, p.hall + 6.7),
                vec3(0., 3.58, p.hall - 0.25),
            ),
            (
                "balcony",
                vec3(x, p.light + 1.62, p.hall + 0.61),
                vec3(0., 2.9, p.hall),
            ),
            (
                "crypt",
                vec3(y, p.dark + 1.62, p.hall + 4.32),
                vec3(y - 2.6 * p.hand, p.dark + 1.8, p.hall),
            ),
            (
                "shrine",
                vec3(0., p.throne + 1.62, p.choir + 2.67),
                vec3(0., p.throne + 2.84, p.choir - 3.1),
            ),
            (
                "upper",
                vec3(x, p.light + 1.62, p.hall + 6.1),
                vec3(x + 1.9 * p.hand, p.light + 2.2, p.hall - 1.7),
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temple_circuits_join_landing_heights_and_cover_both_wings() {
        for i in 0..512u64 {
            let site = Site {
                o: vec3(36., 2.24, -55.),
                front: vec3(0.6, 0., 0.8),
                salt: world::mix(i),
                side: if i % 2 == 0 { 1. } else { -1. },
                kind: (i % 3) as usize,
            };
            let plan = site.plan();
            let paths = site.walks();
            let mut links = vec![plan.spine()];
            for q in [-1., 1.] {
                for z in [Plan::FOYER, plan.hall, plan.choir] {
                    links.push(plan.stair(q, z))
                }
            }
            for (a, b) in &links {
                let d = *a - *b;
                assert!(paths
                    .iter()
                    .any(|v| v.windows(2).any(|p| p == [*a, *b] || p == [*b, *a])));
                // At least 0.26 m of run for each 0.16 m riser.
                assert!(d.with_y(0.).length() >= d.y.abs() * (0.26 / 0.16));
            }
            assert_eq!(paths.len(), 3);
            for route in paths {
                assert_eq!(route.first(), route.last());
                for p in route.windows(2) {
                    let a = p[0];
                    let b = p[1];
                    assert!(a.x == b.x || a.z == b.z);
                    if a.y != b.y {
                        assert!(links.contains(&(a, b)) || links.contains(&(b, a)));
                    }
                    let at = site.at(a.x, a.y, a.z);
                    assert!(site.guard(at) && site.local(at).distance(a) < 0.0001);
                }
            }
        }
    }
}
