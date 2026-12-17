// Terrain, wildlife and settlement selection use the same local land plan.
// Visual transitions are blended in terrain.rs and the meadow instance tint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::island) enum Province {
    Coast,
    DarkForest,
    Swamp,
    Plains,
    Snow,
    Grassland,
    Meadow,
}
impl Province {
    pub const ALL: [Self; 7] = [
        Self::Coast,
        Self::DarkForest,
        Self::Swamp,
        Self::Plains,
        Self::Snow,
        Self::Grassland,
        Self::Meadow,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Coast => "Coast",
            Self::DarkForest => "Dark forest",
            Self::Swamp => "Swamp",
            Self::Plains => "Plains",
            Self::Snow => "Snow peaks",
            Self::Grassland => "Grassland",
            Self::Meadow => "Meadows",
        }
    }
    fn habitats(self) -> [&'static str; 3] {
        match self {
            Self::Coast => ["Shingle banks", "Salt brush", "Drift dunes"],
            Self::DarkForest => ["Fern hollow", "Yew thicket", "Old growth"],
            Self::Swamp => ["Reed fen", "Blackwater pools", "Cypress brake"],
            Self::Plains => ["Chalk flats", "Amber steppe", "Heather downs"],
            Self::Snow => ["Rime pines", "Ice pass", "Snow crown"],
            Self::Grassland => ["Foxtail prairie", "Dry savanna", "Bison grass"],
            Self::Meadow => ["Buttercup vale", "Orchard pasture", "Bluebell bank"],
        }
    }
}
impl Plan {
    fn marsh(&self, p: Vec2) -> f32 {
        let a = (p.x - 51.5 - 3.2 * self.shear) / 13.75;
        let b = (p.y * self.flank + 26.4 - 2.45 * self.shear) / 14.5;
        a.hypot(b)
    }
    // Build beaches in the elevation field that also feeds collision. The
    // ocean channel, original landing quay, galleries and uphill switchbacks
    // have fixed clearances and keep their existing heights.
    fn alluvium(&self, p: Vec2, raw: f32, n: f32, rough: f32, distance: f32) -> f32 {
        let m = self.m;
        let r = p.length();
        let room = m.margin(p.x, p.y);
        if room <= 3. || r < 18. {
            return raw;
        }
        let river = (p.y - m.stream(p.x)).abs();
        let mouth = ramp(5.75, 10.8, river);
        let quay = ramp(3., 13., p.x.abs()).max(ramp(54., 68., p.y.abs()));
        let weight = mouth * quay * ramp(18., 32., r) * ramp(3., 9., room);
        if weight <= 0. {
            return raw;
        }
        let azimuth = p.y.atan2(p.x);
        let spine = azimuth - m.strike.y.atan2(m.strike.x);
        let angle = azimuth + m.phase;
        // Seeded coastline rounded by sediment. Most of the outer sills
        // sit on a shallow, gently graded apron instead of a cliff edge.
        let wave = 3.6 * (angle * 3. + self.shear).sin()
            + 2.3 * (angle * 5. - m.phase).cos()
            + 3.6 * (n - 0.5);
        let reach = 62.7
            + 3.85 * (2. * spine).cos()
            + 2.63 * (4. * spine + m.phase).sin()
            + 8.7 * m.mass
            + (m.extent() - 80.) * (0.56 + 0.18 * (angle * 2.).sin())
            + wave;
        let depth = (reach - r).min(room - 10.4).min(river - 8.6);
        let footing = (0.199 * depth + 0.095 * (rough - 0.5)).min(3.5)
            + ramp(4., 18., depth) * (0.65 + 1.9 * n)
            - ramp(0., -9., depth) * 3.6;
        let bench = raw.max(footing);
        let walkable = 2.34 + 2.94 * n + (rough - 0.5) * 0.83;
        let center = ramp(34., 46., r) * ramp(13., 22., river) * ramp(4., 11., depth);
        let flanks = 1. - ramp(23., 11., vec2(p.x + 54., p.y * self.flank - 29.).length());
        let open = ramp(2.4, 7.1, distance) * flanks;
        // Cut a broad shallow fen behind the strand. Irregular filled pools
        // actually meet sea level and preserve raised land between them.
        let marsh = self.marsh(p) + 0.18 * (rough - 0.5);
        let bog = 0.94 + 1.08 * (rough - 0.5) + 0.64 * n
            - 1.61 * ramp(0.45, 0.79, climate(m, p.x, p.y, 5.3, 0x504f4e44));
        let mut h = lerp(bench, walkable, center * open * (0.76 - 0.2 * n));
        h = lerp(h, bog, ramp(1.38, 0.78, marsh) * ramp(8.2, 12.6, river));
        // Upper limit on the first few metres coming out of the surf.
        // Never lower the mountain walk or the side portals.
        let cap = 0.215 * depth.max(-3.) + 0.024 + 13. * ramp(6.8, 22., depth);
        h = lerp(h, h.min(cap), ramp(0.9, 4.3, distance) * flanks);
        // A gentler launch shelf for every elevation crossing near water.
        let shore = h * (0.54 + 0.46 * ramp(0.55, 4.5, h.abs()));
        let h = lerp(h, shore, open * (1. - ramp(0., 10., depth)));
        lerp(raw, h, weight)
    }
    fn province_at(&self, p: Vec2, y: f32) -> Province {
        use Province::*;
        let m = self.m;
        let shift = (climate(m, p.x, p.y, 12., 664) - 0.5) * 7.;
        if self.marsh(p) + 0.032 * shift < 1.15 && (p.y - m.stream(p.x)).abs() > 10. {
            return Swamp;
        }
        if y < 1.55 + 0.065 * shift {
            return Coast;
        }
        let hill = (p.x + 53.).hypot(p.y * self.flank - 29.);
        if y > 17.2 + 0.44 * shift || (hill < 19. + shift && y > 11.2) {
            return Snow;
        }
        let dist = |i: usize| p.distance(xy(self.anchors[i]));
        if dist(1) < 11.5 + shift || dist(4) < 5. {
            return Grassland;
        }
        if dist(0) < 16. + shift || dist(5) < 14. + shift {
            return DarkForest;
        }
        let flowers = p.distance(xy(self.trails[0][2]));
        if flowers < 17. + shift
            || (p.x > 6. && p.y * self.flank > 18. + shift && p.x < 41. + shift)
        {
            return Meadow;
        }
        let dry = climate(m, p.x, p.y, 27., 164);
        if p.x > 36. + shift && p.y * self.flank > 9. + shift {
            return Plains;
        }
        if p.x < -17. + shift && dry < 0.62 {
            DarkForest
        } else if dry > 0.62 || p.x > 28. + shift {
            Plains
        } else if dry > 0.35 {
            Grassland
        } else {
            Meadow
        }
    }
}
pub(in crate::island) fn province_at(m: Island, u: f32, v: f32, h: f32) -> Province {
    with_plan(m, |plan| plan.province_at(vec2(u, v), h))
}
pub(in crate::island) fn province(m: Island, u: f32, v: f32) -> Province {
    with_plan(m, |plan| {
        let p = vec2(u, v);
        plan.province_at(p, plan.relief(p, 11))
    })
}
pub(in crate::island) fn district_idx(m: Island, u: f32, v: f32) -> usize {
    let tile = climate(m, u, v, 10.2, 0x738b);
    usize::from(tile > 0.39) + usize::from(tile > 0.58)
}
pub(in crate::island) fn district(m: Island, u: f32, v: f32) -> &'static str {
    let p = province(m, u, v);
    p.habitats()[district_idx(m, u, v)]
}
// Prefer a known pocket but never report an anchor on a neighbouring
// island or in water. Callers validate built structures against the mesh.
pub(in crate::island) fn province_anchor(m: Island, which: Province) -> Option<Vec3> {
    use Province::*;
    let origin = with_plan(m, |plan| match which {
        Coast => vec2(0., m.rim - 4.),
        DarkForest => xy(plan.anchors[0]),
        Swamp => vec2(
            51.5 + 3.2 * plan.shear,
            (-26.4 + 2.45 * plan.shear) * plan.flank,
        ),
        Plains => vec2(46., 27. * plan.flank),
        Grassland => xy(plan.anchors[1]),
        Meadow => xy(plan.trails[0][2]),
        Snow => xy(plan.anchors[2]),
    });
    for i in 0..120 {
        let (a, b) = (i as f32 * 2.39996).sin_cos();
        let d = origin + vec2(a, b) * ((i as f32).sqrt() * 1.65);
        if m.margin(d.x, d.y) < 8.5 {
            continue;
        }
        let q = m.point(d.x, d.y, 0.);
        let h = atoll::elevation(m.seed, 11, q.x, q.z, -24.);
        if h > 0.54 && province(m, d.x, d.y) == which {
            return Some(q.with_y(h));
        }
    }
    None
}

#[cfg(test)]
#[test]
fn province_coverage_and_shorelines() {
    for seed in [405, 693417, 408] {
        let mut land = [0usize; 2];
        let mut shores = [0usize; 2];
        let mut counts = [[0usize; 3]; 7];
        let mut coast = [0usize; 2];
        let mut landmarks = [0usize; 7];
        for isle in atoll::islands_for(seed, 11) {
            for (i, pr) in Province::ALL.into_iter().enumerate() {
                if let Some(p) = province_anchor(isle, pr) {
                    landmarks[i] += 1;
                    let (u, v) = isle.local(p);
                    assert!(p.y > 0.5 && province(isle, u, v) == pr);
                }
            }
            for u in (-112..=112).step_by(2) {
                for v in (-112..=112).step_by(2) {
                    let (u, v) = (u as f32, v as f32);
                    if isle.margin(u, v) < 4. {
                        continue;
                    }
                    let q = isle.point(u, v, 0.);
                    for (index, gen) in [10, 11].into_iter().enumerate() {
                        let h = |x: f32, z: f32| atoll::elevation(seed, gen, x, z, -24.);
                        let y = h(q.x, q.z);
                        assert!(y.is_finite());
                        if y > 0.24 {
                            land[index] += 1;
                            if index == 1 {
                                let pr = province_at(isle, u, v, y);
                                counts[pr as usize][district_idx(isle, u, v)] += 1;
                            }
                        }
                        if (-0.39..1.45).contains(&y) {
                            coast[index] += 1;
                            let dx = h(q.x + 0.5, q.z) - h(q.x - 0.5, q.z);
                            let dz = h(q.x, q.z + 0.5) - h(q.x, q.z - 0.5);
                            if dx.hypot(dz) < 0.52 {
                                shores[index] += 1
                            }
                        }
                    }
                }
            }
        }
        eprintln!("seed {seed} dry {land:?} low {coast:?} gentle {shores:?} provinces {counts:?}, anchors {landmarks:?}");
        assert!(land[1] > land[0], "seed {seed} did not enlarge its islands");
        assert!(
            shores[1] > shores[0],
            "seed {seed} did not add gentle landings"
        );
        assert!(
            counts.iter().flatten().all(|n| *n != 0),
            "seed {seed} missing a district"
        );
    }
}
