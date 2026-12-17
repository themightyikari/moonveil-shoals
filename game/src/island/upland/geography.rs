//! Generation 8. Each island has an orographic spine, a grassland lobe,
//! wind-shadow forests and a set of inlets. All geometry is in metres in the
//! island's basis. This plan is independent of the currently displayed world.
use super::*;
use crate::util::{lerp, Rng};
use std::cell::RefCell;

include!("provinces.rs");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::island) enum Biome {
    Forest,
    Plains,
    Mountain,
    Coast,
    Karst,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::island) enum Kind {
    CloudForest,
    FernGully,
    OrchidWood,
    Grassland,
    Wildflowers,
    Savanna,
    Crags,
    AlpineMeadow,
    PineRidge,
    Dunes,
    PalmBay,
    SaltScrub,
    CliffGarden,
    Sinkhole,
    Limestone,
}
impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Self::Forest => "Forest",
            Self::Plains => "Plains",
            Self::Mountain => "Mountain",
            Self::Coast => "Coast",
            Self::Karst => "Karst",
        }
    }
}
impl Kind {
    pub fn name(self) -> &'static str {
        use Kind::*;
        match self {
            CloudForest => "Cloud forest",
            FernGully => "Fern gully",
            OrchidWood => "Orchid wood",
            Grassland => "Tallgrass plain",
            Wildflowers => "Wildflower meadow",
            Savanna => "Savanna",
            Crags => "Summit crags",
            AlpineMeadow => "Alpine meadow",
            PineRidge => "Pine ridge",
            Dunes => "Dunes",
            PalmBay => "Palm bay",
            SaltScrub => "Salt scrub",
            CliffGarden => "Cliff garden",
            Sinkhole => "Sinkhole",
            Limestone => "Limestone terraces",
        }
    }
    fn zone(self) -> Zone {
        use Kind::*;
        let biome = match self {
            CloudForest | FernGully | OrchidWood => Biome::Forest,
            Grassland | Wildflowers | Savanna => Biome::Plains,
            Crags | AlpineMeadow | PineRidge => Biome::Mountain,
            Dunes | PalmBay | SaltScrub => Biome::Coast,
            CliffGarden | Sinkhole | Limestone => Biome::Karst,
        };
        Zone { biome, kind: self }
    }
}
#[derive(Clone, Copy, Debug)]
pub(in crate::island) struct Zone {
    pub biome: Biome,
    pub kind: Kind,
}

pub(in crate::island) const INLAND: [&str; 6] = [
    "Old growth",
    "Open plain",
    "Summit",
    "High pass",
    "Alpine meadow",
    "Fern gully",
];

#[derive(Clone, Copy)]
struct Spur {
    center: Vec2,
    axis: Vec2,
    length: f32,
    width: f32,
    peak: f32,
}
impl Spur {
    fn field(self, p: Vec2) -> f32 {
        let q = p - self.center;
        let a = q.dot(self.axis) / self.length;
        let b = q.perp_dot(self.axis) / self.width;
        (1. - (a * a + b * b).sqrt()) * self.width
    }
}

struct Plan {
    m: Island,
    // Sign of the mountainous flank. The wet and leeward sides may change
    // independently of the court, cave entrances and lagoon access.
    flank: f32,
    outline: usize,
    shear: f32,
    peaks: [Spur; 3],
    bars: [Spur; 4],
    trails: [[Vec3; 8]; 9],
    anchors: [Vec3; 6],
    pass_height: f32,
}
fn xy(p: Vec3) -> Vec2 {
    vec2(p.x, p.z)
}

impl Plan {
    fn new(m: Island) -> Self {
        let mut g = Rng::new(world::key(m.seed, 0x484947484c414e44, m.id as i32, 0, 0));
        let flank = if g.chance(0.5) { 1. } else { -1. };
        let outline = g.below(5);
        let shear = g.sym();
        let mut trails = std::array::from_fn(|k| old_trail(m, k.min(5)));
        // Bend the old trails between the approach points. Shared junctions
        // are assigned once, so the curve doesn't pull one branch off another.
        let d = sign(m);
        let along = g.range(-2.5, 2.5);
        let across = g.range(-3.2, 4.6);
        trails[0][2] += vec3(along, 0., d * across);
        trails[0][3].z += d * across * 0.69;
        for i in 4..8 {
            trails[2][i] = trails[0][2]
        }
        let tilt = g.range(-3.8, 3.8);
        trails[1][3].x += tilt;
        trails[1][4].x += tilt * 0.71;
        trails[1][4].z += d * g.range(-3., 2.);
        trails[1][5].z += d * g.range(-1.9, 1.9);
        let start = if d == flank {
            trails[0][4]
        } else {
            trails[3][1]
        };
        let end = if d == flank {
            trails[0][5]
        } else {
            trails[1][7]
        };
        let j = g.sym();
        let l = g.sym();
        let scale = if m.modern {
            // Old low islands have sediment fans and round ridges. Young
            // uplift preserves steep switchbacks. Regrade both sides of
            // the pass with the same curve so the trail junctions agree.
            let lift = g.range(0.84, 1.13);
            lerp(0.37 + lift * 0.22, 0.55 + lift * 0.5, m.mass)
        } else {
            g.range(0.84, 1.13)
        };
        let p = |x: f32, z: f32, y: f32| vec3(x, 7. + (y - 7.) * scale, z * flank);
        trails[6] = [
            start,
            p(-41. + 1.2 * j, 49.7 + 1.2 * l, 9.5),
            p(-47. + 1.2 * j, 47.4 + 1.3 * l, 12.5),
            p(-53.5 + 1.8 * l, 41.6 - 1.4 * l, 15.9),
            p(-59. + 1.5 * l, 34.6 + j, 20.2),
            p(-62.6 + 1.2 * j, 27.5 + 1.1 * l, 23.8),
            p(-61.5 + 1.9 * j, 21.1 + 0.9 * l, 26.7),
            p(-56.6 + 2. * j, 18.4 + 1.0 * l, 28.9),
        ];
        trails[7] = [
            trails[6][7],
            p(-51.5 + 1.2 * j, 19.4 + 0.9 * l, 25.7),
            p(-50.2 + j, 24.5 + 0.85 * l, 22.0),
            p(-52.4 + j, 29.8 + 0.6 * l, 17.9),
            p(-51. + 0.45 * l, 34. + j, 14.35),
            p(-48.82 + 0.35 * l, 37.6 + 0.4 * j, 10.71),
            p(-46.8 + 0.25 * l, 40.32 + 0.43 * j, 8.59),
            end,
        ];
        let low = if d == flank { 5 } else { 4 };
        let reach = g.range(-5., 2.4);
        let bend = g.range(-3.4, 3.1);
        let q = |x, y, z: f32| vec3(x, y, -z * flank);
        trails[8] = [
            trails[low][1],
            q(10. + bend, 4.05, 50.5 + 0.14 * reach),
            q(13. + bend, 4.53, 57.1 + reach),
            q(18.4 + bend, 4.85, 60.8 + reach),
            q(24.3 + bend, 5.06, 58.9 + reach),
            q(29.5 + bend, 5.44, 55. + reach * 0.62),
            q(29. + bend, 4.88, 49.2 + reach * 0.24),
            trails[low][4],
        ];
        if m.modern {
            // A foreshore erodes back toward its ridges. On broad plates
            // the same plain continues below a longer alluvial apron.
            // Shorten both sides together to avoid a sharp hairpin.
            let allowance = (m.extent() - 80.) / 35.;
            for i in 1..7 {
                let s = (i as f32 * std::f32::consts::PI / 7.).sin();
                let mut delta = (13.5 * allowance - 5.6 * (1. - m.mass)) * s;
                let p = xy(trails[8][i]);
                if delta > 0. {
                    delta = delta.min((m.margin(p.x, p.y) - 11.).max(0.));
                }
                trails[8][i].z -= flank * delta;
                trails[8][i].x += s * (m.mass - 0.5) * 4.9;
            }
            // Do not let the uphill return press against the bend in the
            // gully. The two tracks can differ by seventeen metres here.
            trails[1][6].x = trails[1][6].x.max(-43.5);
        }
        let anchors = [
            trails[1][4],
            trails[8][3],
            trails[6][7],
            trails[6][3],
            trails[6][5],
            trails[1][5],
        ];
        let peaks = std::array::from_fn(|i| {
            let station = [trails[6][6], trails[6][3], trails[7][3]][i];
            let offset = [vec2(-3.1, -1.6), vec2(-0.35, 2.95), vec2(-2.81, 0.51)][i];
            let a = g.range(-1.8, 1.8);
            Spur {
                center: xy(station) + vec2(offset.x, offset.y * flank),
                axis: vec2(a.cos(), a.sin()),
                length: g.range(6.3, 12.8),
                width: g.range(4.9, 8.2),
                peak: [g.range(5., 12.), g.range(10., 20.), g.range(8., 16.)][i],
            }
        });
        let bars = std::array::from_fn(|i| {
            let a = [0.66, -0.86, 2.62, -2.43][i] + g.range(-0.43, 0.43);
            let angle = a + g.range(-0.8, 0.8);
            Spur {
                center: vec2(a.cos(), a.sin()) * g.range(48., 66.),
                axis: vec2(angle.cos(), angle.sin()),
                length: g.range(8., 19.),
                width: g.range(4.5, 12.),
                peak: g.range(2., 13.),
            }
        });
        Self {
            m,
            flank,
            outline,
            shear,
            peaks,
            bars,
            trails,
            anchors,
            pass_height: anchors[2].y,
        }
    }

    // Weighted influence rather than winner-takes-all prevents a vertical
    // step along the line halfway between two traverses of a switchback.
    fn path(&self, p: Vec2) -> (f32, f32) {
        let mut best = 9999.;
        let mut h = 0.;
        let mut total = 0.;
        for (k, line) in self.trails.iter().enumerate() {
            let d = sign(self.m);
            if (k <= 3 && (p.x > 10. || (k % 2 == 0) != (p.y * d > 0.)))
                || ((4..6).contains(&k) && (p.x < -10. || (k == 4) != (p.y * d > 0.)))
                || ((6..=7).contains(&k) && (p.x > -22. || p.y * self.flank < 6.))
                || (k == 8 && (p.x < -6. || p.y * self.flank > -31.))
            {
                continue;
            }
            for pair in line.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let delta = xy(b) - xy(a);
                let from = p - xy(a);
                let len = delta.length_squared();
                if len < 0.001 {
                    continue;
                }
                let t = (from.dot(delta) / len).clamp(0., 1.);
                let dist2 = (from - t * delta).length_squared();
                if dist2 > 121. {
                    continue;
                }
                if dist2 < best {
                    best = dist2
                }
                let weight = ramp(121., 64., dist2) / (dist2 + 0.92).powi(2);
                total += weight;
                h += lerp(a.y, b.y, t) * weight;
            }
        }
        (best.sqrt(), h / total.max(0.0000001))
    }

    // Positive numbers add dry ground, negative numbers cut a watercourse.
    // Cuts are made before benching trails: underwater valleys continue into
    // the hills but the old paths can survive as narrow causeways.
    fn profile(&self, p: Vec2) -> (f32, f32) {
        let u = p.x;
        let v = p.y * self.flank;
        let d = p.y * sign(self.m);
        let j = self.shear;
        let n = (climate(self.m, p.x, p.y, 7.53, 10803) - 0.5) * 2.15;
        let oval =
            |x: f32, y: f32, w: f32, h: f32| (1. - ((u - x) / w).hypot((v - y) / h)) * w.min(h);
        let gulf =
            |x: f32, y: f32, w: f32, h: f32| (1. - ((u - x) / w).hypot((d - y) / h)) * w.min(h);
        // Drowned shoulders undercut the west end of the lagoon. The two
        // axial passages and their covered upper decks retain their footing.
        let (add, cut) = match self.outline {
            // Broad leeward shelf and a rocky promontory above a deep creek.
            0 => (
                oval(3., 50., 39., 17.3)
                    .max(oval(41., 39. + 6. * j, 17., 17.))
                    .max(oval(-38., -46., 18., 12.)),
                gulf(-16., -22., 10.5 + j * 3., 18.).max(oval(58., -36., 10., 20.)),
            ),
            // Interrupted reef. An arm of the lagoon cuts through a low
            // pass, then widens into an outer tidal basin behind the bars.
            1 => (
                oval(-37., -49., 9., 10.)
                    .max(oval(51., -40., 9., 7.))
                    .max(oval(-14., 54., 13., 8.)),
                gulf(-14. + j * 1.9, -35., 10.3, 35.)
                    .max(oval(13., 19. + j * 4., 6.9, 17.))
                    .max(oval(44. + j * 3., 40., 5.6, 22.)),
            ),
            // An asymmetric cape. Two inner coves enter opposite banks.
            2 => (
                oval(-8., -48., 29., 21.)
                    .max(oval(55., 8., 15., 35.))
                    .max(oval(19., 46., 17., 13.)),
                gulf(-22., -14. - 3.1 * j, 15., 9.)
                    .max(oval(11., 23., 7., 13.))
                    .max(oval(-22., -60., 7., 16.)),
            ),
            // A salt marsh in front of the ridge drains into a fork of
            // the lagoon. Small eroded teeth sit on the outside margin.
            3 => (
                oval(32., 50., 16., 11.)
                    .max(oval(-44., -44., 15., 8.))
                    .max(oval(-17., 61., 12., 8.)),
                gulf(-26., -28., 12.4, 8.4 + j * 2.)
                    .max(gulf(-16., -21., 8., 13.))
                    .max(oval(15., -37., 8.8, 21.))
                    .max(oval(39., -50., 4.3, 16.)),
            ),
            // Steep shores dissected by long inlets and satellite hills.
            _ => (
                oval(0., 56., 17., 8.7)
                    .max(oval(-23., -54., 13., 11.))
                    .max(oval(56., -12., 14., 33.)),
                gulf(-18., -30., 12. + j * 2., 21.)
                    .max(oval(11., 35., 8., 33.))
                    .max(oval(-15., 57., 6., 23.))
                    .max(oval(43., -48., 5., 15.)),
            ),
        };
        // Avoid carving the quay and its shallow landing. A smooth change
        // of width creates a tidal pool behind the outer beach on wet rims.
        let protected = 12.5 * ramp(11., 3., u.abs()) + 15. * ramp(9., 2., (u - 32.).abs());
        (add + n, cut + n - protected)
    }
    // Vary the actual coast and the form of its relief. A submerged inlet
    // and its rock stacks can replace a continuous apron around one flank.
    fn land(&self, p: Vec2) -> (f32, f32, f32) {
        let m = self.m;
        let (u, v) = (p.x, p.y);
        let a = v.atan2(u);
        let r = p.length();
        let tilt = a + m.phase;
        let n = climate(m, u, v, 17.1, 632);
        let bay = climate(m, u, v, 9.4, 813);
        let lobe = match self.outline {
            0 => 4.7 + 10.6 * tilt.sin() + 6.3 * (a * 3. - m.phase).cos(),
            1 => -5.7 + 9.2 * (a * 2. + m.phase).cos() + 4.1 * (a * 7.).sin(),
            2 => 5.1 + 4.1 * (a * 4. + m.phase).sin() + 4.6 * (a * 8. - m.phase).cos(),
            3 => -1.9 + 9.5 * (a * 3. + m.phase).sin() + 6.7 * (a * 5. + m.phase).sin(),
            _ => -6.9 + 8.5 * tilt.cos() + 3.5 * (a * 2. - m.phase).sin(),
        };
        let shore =
            (m.rim + 0.5 + 1.46 * lobe + 19. * (n - 0.5) + 5.2 * (bay - 0.5)).clamp(28., 71.);
        let mut exterior = shore - r;
        let mut stack = 0f32;
        for bar in self.bars {
            let h = bar.field(p) + (bay - 0.5) * 2.;
            stack = stack.max(ramp(0., bar.width * 0.92, h) * bar.peak);
            exterior = exterior.max(h);
        }
        let reach =
            (self.shear * 3.7 + 2.1) * (2. * a - m.phase).sin() + 2.9 * (4. * a + m.phase).sin();
        let inlet = r - m.bowl - reach;
        let hill = vec2(u + 52.8, v * self.flank - 30.);
        let mountain = 1. - (hill.x / 18.9).hypot(hill.y / 23.);
        let plain = xy(self.anchors[1]);
        let field = vec2((u - plain.x) * 0.78, (v - plain.y) * 1.1).length();
        let bunting = climate(m, u, v, 5.7, 312);
        let plain_size = 11.4 + 4.77 * (n - 0.5) + 2.55 * (bunting - 0.5);
        let plateau = plain_size - field;
        let buttress = mountain * 19.5 + 2. + 1.9 * (bay - 0.5);
        let (promontory, cut) = self.profile(p);
        let dry = exterior
            .max(buttress)
            .max(plateau)
            .max(promontory)
            .min(inlet)
            .min(-cut)
            .min(72.2 - r);
        (dry, stack, plateau)
    }

    // A different drainage history changes which part of the footprint
    // survives above high tide. Above the river we model the actual roof in
    // the same connected mesh as the downstream water and inland galleries.
    fn sculpt(&self, p: Vec2, surface: f32, n: f32, detail: f32) -> f32 {
        use crate::island::atoll::Form::*;
        let m = self.m;
        let form = m.form();
        if form == Lagoon {
            return surface;
        }
        let (u, v) = (p.x, p.y);
        let r = p.length();
        let d = v * self.flank;
        let skew = self.shear;
        let shore = 2.8 * (n - 0.5) + 1.2 * (detail - 0.5);
        let inlet = |x: f32, y: f32, w: f32, h: f32| {
            (1. - ((u - x) / w).hypot((d - y) / h)) * w.min(h) + shore
        };
        let sea = (v - m.stream(u)).abs();
        let serrate = (u * 0.27 + v * 0.24 + m.phase).cos() + 0.6 * (v * 0.51 - u * 0.14).sin();
        let mut y = surface;
        let (land, cut) = match form {
            Mesa => (
                inlet(1., 0., 50., 37.)
                    .max(inlet(-8., -32., 42., 27.))
                    .max(inlet(33., 36., 26., 26.)),
                inlet(49., -40., 8.6, 24. + skew * 7.)
                    .max(inlet(14., 60., 6.7, 19.))
                    .max(inlet(-57., -29., 17., 8.7)),
            ),
            Sound => (
                inlet(-48., -34., 14., 10.)
                    .max(inlet(56., -21., 12., 12.))
                    .max(inlet(-14., 60., 7., 7.2)),
                inlet(-36., -9., 44., 18.6)
                    .max(inlet(-8., -47., 10.8, 26.))
                    .max(inlet(43., -29., 17., 33.))
                    .max(inlet(-58., 10., 17., 14.)),
            ),
            Cape => (
                inlet(15., -10., 46., 38.)
                    .max(inlet(56., -18., 13.5, 29.))
                    .max(inlet(2., -48., 29., 17.)),
                inlet(-45., -5., 43., 21. + skew * 6.)
                    .max(inlet(-18., 54., 11., 24.))
                    .max(inlet(48., 38., 14., 27.))
                    .max(inlet(-42., -46., 22., 8.4)),
            ),
            Narrows => (
                inlet(-20., -20., 23., 16.)
                    .max(inlet(5., 12., 23., 13.))
                    .max(inlet(-51., -37., 12., 11.)),
                inlet(-35., -7., 42., 10.)
                    .max(inlet(-22., -42., 7.8, 27.))
                    .max(inlet(17., -32., 6., 42.))
                    .max(inlet(13. + 6. * skew, 39., 7.8, 32.))
                    .max(inlet(42., -30., 9.8, 26.))
                    .max(inlet(50., 27., 13.2, 32.))
                    .max(inlet(-41., -22., 9.2, 31.)),
            ),
            Lagoon => unreachable!(),
        };
        let shoulder = (land + serrate).min(71. - r);
        let rise = if form == Mesa {
            let center = (u + 13.).hypot((d + 14.) * 1.19);
            8.8 + 10.3 * n + 12.5 * ramp(38., 0., center)
        } else {
            3.2 + 9.4 * n
        };
        let shelf = 0.35 * shoulder + ramp(1.9, 15., shoulder) * rise + 0.59 * serrate;
        y = lerp(
            y,
            y.max(shelf),
            ramp(-3.2, 2.8, shoulder) * ramp(5.3, 12., sea),
        );
        let throat = cut + 1.21 * serrate;
        y = lerp(y, y.min(-1.2 - 0.51 * throat), ramp(-3.1, 3.7, throat));
        // West and north peninsulas taper off beneath the reef. Small stacks
        // sit offshore, separated from the mainland by their own tidal cut.
        let bank = match form {
            Mesa => inlet(-52., -29., 7.2, 4.8),
            Sound => inlet(-51., -17., 7.35, 6.35).max(inlet(-40., -14., 4.4, 5.9)),
            Cape => inlet(-37., -4., 6., 8.2).max(inlet(-50., -9., 5.8, 5.6)),
            Narrows => inlet(-41., -18., 5.5, 8.9).max(inlet(-54., -30., 5.2, 7.3)),
            Lagoon => 0.,
        };
        let island = bank + serrate * 0.62;
        y = lerp(
            y,
            y.max(1.31 * island + 2.4 * ramp(0., 4., island)),
            ramp(-3.8, 0.7, island) * ramp(5.8, 10.9, sea),
        );
        let keep = ramp(2.8, 9., u.abs()) * ramp(75., 69.5, r);
        lerp(surface, y, keep)
    }

    // A drowned spur, a knife-edged ridge, and the broad back of a plate
    // each keep their own silhouette at the same tide. Work along strike
    // in plan view. A local constriction can open sea between two lobes.
    fn plate(&self, p: Vec2, surface: f32, distance: f32, n: f32, rough: f32, detail: f32) -> f32 {
        let m = self.m;
        let r = p.length();
        if r < 30. {
            return surface;
        }
        let room = m.margin(p.x, p.y);
        let mass = m.mass;
        let skew = self.shear;
        let tilt = m.phase;
        let a = p.dot(m.strike);
        let b = p.perp_dot(m.strike);
        // The tidal cuts and mountain walk are part of the route graph.
        // Leave the beaches below the quays gently sloping and the
        // channels open, even when a ridge reaches beyond the portals.
        let sea = (p.y - m.stream(p.x)).abs();
        let core = ramp(30., 48., r) * ramp(4.1, 11., p.x.abs()) * ramp(7., 14., sea);
        if core <= 0. {
            return surface;
        }
        let field = xy(self.anchors[1]).distance(p);
        let step = ramp(1.95, 5.36, distance) * ramp(4.1, 10., field);
        // Warped coordinates for runnels along bedding and drainage lines.
        // Use broad noise for ridge position. Fine grain moves the actual
        // rock skin, never the whole mountain over a single terrain cell.
        let warp = (rough - 0.5) * 1.78 + (detail - 0.5) * 0.24;
        let x = a + warp + (b * 0.19 + tilt).sin() * 0.83;
        let bend = (x * 0.058 + tilt).sin() * (4.9 + 4.2 * mass) + 0.10 * x * skew;
        let y = b + bend + (n - 0.5) * 5.1;
        let l = m.extent() - 13.3;
        let width = 23. + mass * 46. + 8.1 * skew;
        let ellipse = |u: f32, v: f32, rx: f32, ry: f32| {
            (1. - ((x - u) / rx).hypot((y - v) / ry)) * rx.min(ry)
        };
        let jag =
            2.2 * (rough - 0.5) + 0.46 * (detail - 0.5) + 0.85 * (a * 0.31 + b * 0.16 + tilt).sin();
        let (bank, cove, slope) = match self.outline {
            // A high, double-crested back broken by deep inlets.
            0 => (
                ellipse(-1., 1., l * 0.90, width)
                    .max(ellipse(l * 0.65, 12., l * 0.36, width * 0.46))
                    .max(ellipse(-l * 0.69, -17., l * 0.30, width * 0.50)),
                ellipse(l * 0.48, -width * 0.73, 15.2, 27.).max(ellipse(
                    -l * 0.53,
                    width * 0.55,
                    10.7,
                    33.,
                )),
                1.52,
            ),
            // A low sill and reef-fringed coves between sandy lobes.
            1 => (
                ellipse(0., 0., l, width * 0.59)
                    .max(ellipse(-l * 0.36, 16., l * 0.50, width * 0.63))
                    .max(ellipse(l * 0.67, -13., l * 0.35, width * 0.69)),
                ellipse(l * 0.34, -17., 8.7, 26.).max(ellipse(-l * 0.66, 21., 12.3, 38.)),
                0.63,
            ),
            // Parallel ridges separated by a drowned valley.
            2 => (
                ellipse(4., -width * 0.37, l * 0.96, width * 0.51).max(ellipse(
                    -8.,
                    width * 0.44,
                    l * 0.88,
                    width * 0.53,
                )),
                ellipse(l * 0.71, width * 0.06, l * 0.32, 9.6).max(ellipse(
                    -l * 0.83,
                    -width * 0.09,
                    l * 0.37,
                    8.7,
                )),
                1.19,
            ),
            // Split headland, one long horn and one eroded arm.
            3 => (
                ellipse(-l * 0.14, 2., l * 0.83, width * 0.73)
                    .max(ellipse(l * 0.69, 12., l * 0.31, width * 0.54))
                    .max(ellipse(-l * 0.66, -22., l * 0.28, width * 0.46)),
                ellipse(-l * 0.56, width * 0.54, 14., 32.).max(ellipse(l * 0.61, -21., 19., 24.)),
                0.92,
            ),
            // Steep amphitheatre and an outlying stack across a tidal cut.
            _ => (
                ellipse(l * 0.03, 1., l * 0.93, width).max(ellipse(-l * 0.91, 1., 9., 8.6)),
                ellipse(0., -width * 0.72, l * 0.52, 0.57 * width).max(ellipse(
                    -l * 0.76,
                    2.,
                    6.,
                    width,
                )),
                1.91,
            ),
        };
        let contour = (bank + jag)
            .min(1.2 * jag - cove)
            .min(room - 11. + jag * 0.54);
        // Seeded erosion removes real land area from small islands. The
        // largest ones instead gain a long, passable coastal hinterland.
        let exposure = ramp(0.25, 0.85, mass);
        let abrasion = 1. - ramp(0.15, 0.69, mass);
        let wind = (r * 0.09 + tilt).sin() * 3. + 4. * (rough - 0.5);
        let remnant = contour
            .min(24. + 44. * mass + wind + 4. * n - r)
            .max(6.5 - (p.y * self.flank - 19. + 0.16 * p.x).abs() - (p.x + 43.).abs() * 0.12);
        let drop = 0.54 * remnant.min(0.) - ramp(0., -13., remnant) * 3.5;
        let mut base = lerp(
            surface,
            surface.min(drop + remnant.max(0.) * 0.85),
            abrasion * step * ramp(7., -3., remnant),
        );
        let cutoff = 1. - ramp(-0.7, 3.6, contour);
        let line = (x * 0.126 + tilt + 1.73 * n).sin() + 0.6 * (b * 0.212 + rough * 0.9).cos();
        let crest = (0.52 + 0.48 * (a * 0.087 + tilt).sin())
            * ramp(22., 3.4, (y - 5.4 * line).abs())
            * ramp(6., 19., contour);
        let brow = 0.41 + 0.59 * ramp(0.22, 0.76, n + 0.13 * line);
        let uplift = (2.3 + 8.5 * brow + 17. * crest + 5.4 * (rough - 0.5)) * slope;
        let eroded = (contour.min(0.) * 0.59 - 2.1 * ramp(0., -6., contour))
            + 0.27 * contour.max(0.)
            + ramp(-1.4, 16.8, contour) * uplift
            + 0.41 * (detail - 0.5);
        let strength = ramp(34., 59., r) * exposure * step;
        let gain = base.max(eroded);
        base = lerp(
            base,
            lerp(
                gain,
                eroded,
                ramp(60., 82., r).max(ramp(-2., 4., cove) * cutoff),
            ),
            strength,
        );
        // Chutes cut across the dip into benches, with loose debris at the toe.
        let bedding = 0.14 * a - 0.085 * b + 1.2 * (n - 0.5);
        let fault = (a * 0.44 + b * 0.19 + 2.25 * rough + tilt).sin();
        let bench = (base * 1.47 + bedding).sin() * 0.32 + (base * 3.15 + bedding).sin() * 0.09;
        let tooth =
            0.77 * line + 2.37 * (detail - 0.5) + 1.38 * rough - 2.82 * ramp(0.57, 0.93, fault);
        let face = ramp(1.2, 6.8, base) * ramp(1.76, 5.76, distance) * ramp(5., 10., field);
        base += face * (tooth + bench);
        // Do not let a headland enclose an accessible harbour or
        // run into a neighbouring island and truncate the outer beach.
        lerp(surface, base, core)
    }

    #[cfg(test)]
    fn height(&self, p: Vec2) -> f32 {
        self.relief(p, 9)
    }
    fn relief(&self, p: Vec2, generator: u32) -> f32 {
        let (u, v) = (p.x, p.y);
        let m = self.m;
        let (edge, stack, plain) = self.land(p);
        let (distance, grade) = self.path(p);
        let base = m.coast(u, v);
        let exposure = ramp(2.75, 13., u.abs())
            * ramp(6.8, 15., (v - m.stream(u)).abs())
            * ramp(15., 27., p.length());
        let reach = ramp(47., 56., v.abs()) * ramp(3., 9., u.abs());
        let n = climate(m, u, v, 13.7, 4);
        let rough = climate(m, u, v, 6.2, 331);
        let detail = climate(m, u, v, 2.6, 200);
        let ridge = (1. - (rough * 2. - 1.).abs()).powi(2);
        let mut y = 0.271 * edge
            + ramp(1.35, 13.8, edge) * (1.5 + 8.5 * n + 3.5 * (rough - 0.5) + ridge * 1.7);
        y = y.max(stack.min(edge.max(0.) * 1.67));
        if edge < 0. {
            y = 0.30 * edge - ramp(0., -10., edge) * 4.2;
        }
        let shoulder = vec2(u + 53., v * self.flank - 28.5);
        let cone = (shoulder.x / 20.7).hypot(shoulder.y / 24.6);
        let mountain = ramp(1.11, 0.11, cone);
        let mut summit = 0f32;
        for facet in self.peaks {
            let influence = ramp(-2.3, facet.width, facet.field(p) + 2.2 * (rough - 0.5));
            summit = summit.max(facet.peak * influence);
        }
        let upstream = 0.47 + 0.53 * ramp(50., 17., v * self.flank);
        y += ramp(-2.4, 5.2, edge)
            * (mountain * (self.pass_height * 0.48 * upstream + ridge * 1.3) + summit * 0.47);
        // Broad meadows with a smaller drainage pattern between headlands.
        let depression = ramp(-5.5, 3., plain);
        let slopecut = 0.53 * (n - 0.5) + 0.13 * (rough - 0.5);
        y = lerp(y, 4.64 + slopecut * 3.1, depression);
        let cove = ramp(8., 30., u.abs()) * ramp(-0.3, 3., edge);
        let flats = xy(self.anchors[0]).distance(p);
        let valley = ramp(19., 6., flats) * cove;
        y = lerp(y, 5.4 + (n - 0.5) * 4.2 + (rough - 0.5) * 1.1, valley);
        y += 0.38 * (detail - 0.5) + 0.16 * (climate(m, u, v, 1.74, 6331) - 0.5);
        let (cape, cut) = self.profile(p);
        // The older beach approach is a low saddle along u=0. New headlands
        // terminate on its sides so swimmers can still land from the sea.
        let cap = ramp(1., 6., cape) * ramp(48., 56., v.abs()) * ramp(3.6, 13.5, u.abs());
        let dry_ridge = if self.outline == 2 {
            15.
        } else if self.outline == 0 {
            10.
        } else {
            4.
        };
        y += ramp(2., 12., cape) * ramp(7., 13., edge) * dry_ridge * (0.28 + n);
        y = lerp(base, y, exposure.max(reach).max(cap));
        y = lerp(
            y,
            y.min(-0.6 - cut * 0.49),
            ramp(-3.2, 2.5, cut) * ramp(3.5, 9.4, u.abs()),
        );
        if generator >= 9 {
            y = self.sculpt(p, y, n, detail);
        }
        if generator >= 10 {
            y = self.plate(p, y, distance, n, rough, detail);
        }
        if generator >= 11 {
            y=self.alluvium(p,y,n,rough,distance);
        }
        // Weathered headwalls descend into the trail's surroundings.
        // A smooth vertical envelope prevents isolated needle-like peaks
        // at the intersection of two rock spurs and a hairpin turn.
        let range = ramp(31., 45., -u) * ramp(9., 18., v * self.flank);
        if range > 0. && distance < 10.7 {
            let relief = distance * (0.79 + 0.35 * n) + 0.1;
            let benched = grade + relief * ((y - grade) / relief).tanh();
            y = lerp(y, benched, range * ramp(10.7, 6.3, distance));
        }
        // Keep switchbacks level across the full player capsule, fit the
        // shoulders into the hillside and round off junctions.
        let trail = if u < -38. && v * self.flank > 14. {
            ramp(6.25 + detail * 0.76, 1.5, distance)
        } else {
            ramp(
                lerp(8.1, 4.85, ramp(-2., 4., cut)) + detail * 1.65,
                1.87,
                distance,
            )
        };
        y = lerp(
            y,
            grade + (detail - 0.5) * 0.094,
            trail * ramp(0.85, 4.6, u.abs()),
        );
        // A broad hanging meadow in the saddle, with a gentle slope
        // towards the head of the forest trail and away from the summit.
        let field = self.anchors[4];
        let rel = p - xy(field);
        let basin = ramp(10.8, 5.1, (rel.x - 1.64).hypot(rel.y)) * ramp(72., 67., p.length());
        let grade = field.y - 0.19 * rel.x - 0.314 * rel.y * self.flank
            + (rough - 0.5) * 0.57
            + (detail - 0.5) * 0.134;
        let buffer = ramp(10.7, 7.8, rel.length());
        y = lerp(y, grade, basin * buffer);
        // On the tallest mountains the hanging meadow intersects the
        // approach to the summit. Ease this final rise into the saddle.
        if generator >= 9 && self.pass_height > 31.2 {
            let pass =
                ramp(31.2, 31.5, self.pass_height) * ramp(7., 3., p.distance(xy(self.anchors[2])));
            y -= 0.145 * pass * (y - 27.).max(0.);
        }
        if generator >= 9 && u < -30. && v * self.flank > 8. {
            // Retain an intact metre-wide path over the eroded ridge.
            // Faults run downslope, crossing horizontal wave-cut steps.
            let coast = ramp(58., 69., p.length())
                * ramp(1.95, 5.1, distance)
                * ramp(8., 16., v * self.flank)
                * ramp(-31., -41., u);
            if coast > 0. {
                let along = 66. * (v * self.flank).atan2(-u);
                let fault = (along * 0.68 + m.phase + 1.9 * rough).cos();
                let face = (along * 1.47 - n * 3.25).sin();
                let flute = 2.26 * fault + 1.14 * face + 1.33 * (detail - 0.5)
                    - 4.38 * ramp(0.52, 0.94, -fault);
                let reach = 5.83 * ramp(69., 76., p.length());
                let sandstone = y + flute - reach;
                let level = 0.76 * (sandstone * 1.29 + 0.27 * along + rough).sin();
                y = lerp(y, sandstone + level, coast);
            }
        }
        let court = (u + 29.).hypot(v - 28. * sign(m));
        y = lerp(y, 5., ramp(13.5, 8.45, court));
        let portal = (u - 32.).abs().max((v.abs() - 42.).abs() + 3.);
        y = lerp(y, 4.4, ramp(11.9, 6.4, portal));
        y
    }

    fn sample(&self, p: Vec2) -> (Zone, Site) {
        let m = self.m;
        let (u, v) = (p.x, p.y);
        let (edge, _, plain) = self.land(p);
        let (distance, grade) = self.path(p);
        // A broad shelf has a new inland climate beyond the former surf.
        // Estimate height from the same deformation that grew this bank.
        let true_grade = if m.cave!=0 {self.relief(p,11)} else {0.};
        let edge = if m.cave!=0 {
            true_grade * 2.22
        } else if m.modern && p.length_squared() > 38. * 38. {
            let relief = self.plate(
                p,
                edge * 0.45,
                distance,
                climate(m, u, v, 13.7, 4),
                climate(m, u, v, 6.2, 331),
                climate(m, u, v, 2.6, 200),
            );
            relief * 2.22
        } else {
            edge
        };
        let exposure = 0.5 + 0.5 * (m.phase + u.atan2(v)).cos();
        let wet = climate(m, u, v, 16.4, 111);
        let cluster = climate(m, u, v, 8.1, 702);
        let fine = climate(m, u, v, 3.7, 391);
        let bank = climate(m, u, v, 11.7, 7809);
        let trail = track_profile(distance, fine, cluster);
        let center = |i: usize| xy(self.anchors[i]).distance(p);
        let near_peak = center(2);
        let near_gully = center(5);
        let near_meadow = center(4);
        let oldgrowth = center(0);
        let orchard = (u + 29.).hypot(v - sign(m) * 28.);
        let flowerbed = xy(self.trails[0][2]).distance(p);
        let pasture = center(1);
        let forest_core = ramp(21., 7., oldgrowth + 2.7 * (cluster - 0.5));
        let woods = forest_core.max(ramp(14.8, 6.4, near_gully));
        let field = ramp(-6., 3., plain).max(ramp(20., 8., flowerbed + 5.6 * (fine - 0.5)));
        let high = (u + 53.).hypot(v * self.flank - 31.);
        let alpine = ramp(25., 11., high + 4.8 * (cluster - 0.5))
            .max(ramp(9., 2., distance) * ramp(8., 14., grade));
        let summit = ramp(11., 3., near_peak + 2. * (fine - 0.5));
        let scrub = 0.56 * wet + 0.24 * cluster + 0.13 * fine + 0.17 * (1. - exposure);
        let arid = ramp(3.6, 0.1, edge.max(5. - distance));
        let ravine = ramp(10., 3., near_gully);
        let moisture = (0.25
            + 0.47 * wet
            + 0.19 * bank
            + 0.14 * (1. - exposure)
            + 0.31 * woods
            + 0.25 * ravine
            - 0.14 * alpine
            - 0.18 * field
            - 0.16 * arid)
            .clamp(0.16, 1.);
        let suntrap = ramp(9.6, 3.8, near_meadow);
        let forest = (ramp(0.34, 0.8, scrub + 0.19 * (moisture - 0.5)).max(woods * 0.98)
            * (1. - field * 0.94)
            * (1. - arid * 0.76)
            * (1. - 0.71 * alpine)
            * (1. - 0.88 * suntrap))
            .clamp(0., 1.);
        let light = (1. - 0.79 * forest + 0.22 * (cluster - 0.5) + 0.12 * trail).clamp(0.07, 1.);
        let flower = (0.11
            + 0.54 * climate(m, u, v, 5., 305)
            + field * 0.51
            + suntrap * 0.57
            + 0.12 * exposure
            + 0.12 * ravine
            - 0.23 * forest
            - 0.36 * summit)
            .clamp(0., 1.);
        use Kind::*;
        let kind = if near_peak < 5.75 || summit > 0.36 {
            Crags
        } else if near_meadow < 5.3 {
            AlpineMeadow
        } else if center(3) < 4.21 {
            PineRidge
        } else if oldgrowth < 5.3 && oldgrowth < near_gully {
            CloudForest
        } else if near_gully < 5.85 {
            FernGully
        } else if pasture < 5. {
            Grassland
        } else if flowerbed < 7.2 {
            Wildflowers
        } else if alpine > 0.38 {
            if suntrap > 0.36 || bank > 0.68 {
                AlpineMeadow
            } else if cluster > 0.35 && high > 7. {
                PineRidge
            } else {
                Crags
            }
        } else if u > 15. && (v.abs() < 32. || (u - 32.).abs() < 9. && v.abs() < 43.) {
            if karst::roof(m, u, v) < 0.2 && karst::reserved(m, u, v) {
                Sinkhole
            } else if wet > 0.45 || v.abs() > 30. {
                CliffGarden
            } else {
                Limestone
            }
        } else if woods > 0.49 {
            if ravine > 0.5 || bank < 0.26 {
                FernGully
            } else {
                CloudForest
            }
        } else if edge < 3.28 + fine * 1.47 && distance > 1.9 && orchard > 8.7 {
            if exposure > 0.68 {
                SaltScrub
            } else if wet > 0.4 {
                PalmBay
            } else {
                Dunes
            }
        } else if field > 0.45 || (forest < 0.47 && light > 0.61) {
            if exposure > 0.6 && cluster > 0.34 || (plain > -4. && pasture > 7. && bank > 0.42) {
                Savanna
            } else if flower > 0.71 || field > 0.53 && plain < -1. {
                Wildflowers
            } else {
                Grassland
            }
        } else if orchard < 12.8 || flower > 0.27 && light > 0.38 {
            OrchidWood
        } else if bank > 0.65 && moisture > 0.68 {
            FernGully
        } else {
            CloudForest
        };
        // Keep the distribution of grasses, woodland and game consistent with
        // the colours and names on the ground. The three districts in each
        // province are actual plant communities with independent seed patches.
        let (kind,forest,moisture,light,flower) = if m.cave!=0 {
            let d=district_idx(m,u,v);
            let cover=1.-trail;
            let province=self.province_at(p,true_grade);
            let (type_,shade,wet,bloom)=match province {
                Province::Swamp=>([FernGully,Sinkhole,OrchidWood][d],
                    [0.22,0.36,0.72][d]+0.22*cluster,1.,flower*0.24),
                Province::Snow=>([PineRidge,AlpineMeadow,Crags][d],
                    [0.5,0.11,0.02][d]*cluster,moisture*0.51,flower*0.08),
                Province::DarkForest=>([FernGully,CloudForest,OrchidWood][d],
                    forest.max(0.68+0.3*cluster),moisture.max(0.7),flower*0.23),
                Province::Meadow=>([Wildflowers,OrchidWood,Grassland][d],
                    [0.12,0.63,0.08][d]*cluster,moisture.max(0.51),flower.max(0.43+0.45*cluster)),
                Province::Grassland=>([Grassland,Savanna,Grassland][d],
                    forest*0.18,moisture,flower*0.37),
                Province::Plains=>([Limestone,Savanna,Wildflowers][d],
                    forest*0.24,moisture*0.38,flower*[0.12,0.18,0.69][d]),
                Province::Coast=>(kind,forest,moisture,flower),
            };
            (type_,shade*cover,wet,(1.-0.81*shade*cover+0.13*(cluster-0.5)).clamp(0.09,1.),bloom*cover)
        } else {(kind,forest,moisture,light,flower)};
        let habitat = match kind {
            CloudForest => Habitat::Rainforest,
            FernGully => Habitat::FernGully,
            OrchidWood => Habitat::Orchard,
            Grassland | AlpineMeadow | Wildflowers => Habitat::Meadow,
            Savanna | Crags | SaltScrub => Habitat::Heath,
            PalmBay | PineRidge => Habitat::Grove,
            Dunes => Habitat::Strand,
            CliffGarden | Sinkhole | Limestone => Habitat::Karst,
        };
        (
            kind.zone(),
            Site {
                habitat,
                forest,
                moisture,
                light,
                flower,
                trail,
            },
        )
    }
}

// The path layout and coastal primitives are invariant across samples.
// Keep one plan per island and survey thread. Neither ambient world state
// nor the order in which the preview and live maps are read changes it.
fn with_plan<R>(m: Island, f: impl FnOnce(&Plan) -> R) -> R {
    thread_local! {
        static CACHE:RefCell<[Option<Plan>;atoll::MAX_ISLANDS]>=const{RefCell::new([const{None};atoll::MAX_ISLANDS])};
    }
    CACHE.with(|cache| {
        let mut both = cache.borrow_mut();
        let slot = &mut both[m.id];
        if slot.as_ref().map(|p| (p.m.seed, p.m.o,p.m.cave)) != Some((m.seed, m.o,m.cave)) {
            *slot = Some(Plan::new(m))
        }
        f(slot.as_ref().unwrap())
    })
}
pub(super) fn cover(m:Island,u:f32,v:f32)->(Kind,Site) {
    let (zone,site)=with_plan(m,|plan|plan.sample(vec2(u,v)));
    (zone.kind,site)
}
pub(in crate::island) fn zone(m: Island, u: f32, v: f32) -> Zone {
    with_plan(m, |plan| plan.sample(vec2(u, v)).0)
}
pub(in crate::island) fn anchor(m: Island, k: usize) -> Vec3 {
    with_plan(m, |plan| plan.anchors[k])
}
pub(super) fn sample(m: Island, u: f32, v: f32) -> Site {
    with_plan(m, |plan| plan.sample(vec2(u, v)).1)
}
fn track_profile(distance: f32, fine: f32, cluster: f32) -> f32 {
    ramp(1.56 + fine * 0.58, 0.49 + cluster * 0.23, distance)
}
// Per-root path query, without recomputing relief and habitat.
pub(in crate::island) fn path_wear(m: Island, u: f32, v: f32) -> f32 {
    let distance = with_plan(m, |plan| plan.path(vec2(u, v)).0);
    if distance > 2.14 {
        return 0.;
    }
    track_profile(
        distance,
        climate(m, u, v, 3.7, 391),
        climate(m, u, v, 8.1, 702),
    )
}
pub(super) fn height(m: Island, generator: u32, u: f32, v: f32) -> f32 {
    with_plan(m, |plan| plan.relief(vec2(u, v), generator))
}
pub(super) fn trail(m: Island, k: usize) -> [Vec3; 8] {
    with_plan(m, |plan| plan.trails[k])
}
pub(super) fn reserved(m: Island, u: f32, v: f32) -> bool {
    with_plan(m, |plan| {
        let p = vec2(u, v);
        plan.path(p).0 < 1.86 + 0.55 * ramp(8., 3., p.distance(xy(plan.trails[3][0])))
            || plan
                .anchors
                .iter()
                .any(|&q| xy(q).distance_squared(p) < 2.48 * 2.48)
    })
}

pub(in crate::island) fn inland_view(mut c: Camera, idx: usize) -> Camera {
    let list = atoll::islands(world::active().seed);
    let m = list[(idx / INLAND.len()) % list.len()];
    let k = idx % INLAND.len();
    let p = standing(m, anchor(m, k));
    let (toward, drop) = with_plan(m, |plan| {
        let t = plan.trails;
        match k {
            0 => (t[1][3], 0.23),
            1 => (t[8][5], 0.93),
            2 => (vec3(-14., 0., 4. * plan.flank), 21.8),
            3 => (t[6][5], -5.2),
            4 => (t[7][3].lerp(t[6][3], 0.58), 5.02),
            _ => (t[1][6], 0.49),
        }
    });
    c.look(p, m.point(toward.x, toward.z, p.y - drop));
    c.eye = p;
    c.float = false;
    c.motion = Default::default();
    c.motion.foot = true;
    c.fov = if k == 2 { 82. } else { 74. };
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_sizes_change_actual_dry_area_and_relief() {
        let mut least = f32::MAX;
        let mut most = 0_f32;
        let mut low = f32::MAX;
        let mut high = 0_f32;
        let goals = [
            Kind::CloudForest,
            Kind::Grassland,
            Kind::Crags,
            Kind::PineRidge,
            Kind::AlpineMeadow,
            Kind::FernGully,
        ];
        for seed in [405, 693417, 2036, 81, 1317, 507, 9597] {
            for m in atoll::islands_for(seed, 10) {
                let plan = Plan::new(m);
                let mut dry = 0.;
                for i in -28..=28 {
                    for j in -28..=28 {
                        let u = i as f32 * 4.;
                        let v = j as f32 * 4.;
                        if m.margin(u, v) < 0. {
                            continue;
                        }
                        let p = m.point(u, v, 0.);
                        let y = atoll::elevation(seed, 10, p.x, p.z, -24.);
                        assert!(y.is_finite());
                        if y > 0. {
                            assert!(p.x.abs().max(p.z.abs()) < 246.);
                            dry += 16.;
                        }
                    }
                }
                least = least.min(dry);
                most = most.max(dry);
                for (&p, &kind) in plan.anchors.iter().zip(&goals) {
                    let q = m.point(p.x, p.z, 0.);
                    let y = atoll::elevation(seed, 10, q.x, q.z, -24.);
                    assert!(y > 2.5, "flooded {kind:?} on {seed}/{}", m.id);
                    assert_eq!(plan.sample(xy(p)).0.kind, kind);
                    if kind == Kind::Crags {
                        low = low.min(y);
                        high = high.max(y);
                    }
                }
            }
        }
        assert!(least > 0. && most > least * 1.9);
        assert!(high - low > 8.);
    }
    #[test]
    fn map_styles_and_dry_habitat_stops() {
        use Kind::*;
        let stops = [
            CloudForest,
            Grassland,
            Crags,
            PineRidge,
            AlpineMeadow,
            FernGully,
        ];
        let mut subregions = std::collections::HashSet::new();
        let mut coastlines = std::collections::HashSet::new();
        let mut styles = std::collections::HashSet::new();
        for seed in (0..96).chain([405, 693417, 2036, u64::MAX]) {
            for m in atoll::islands_for(seed, 9) {
                let plan = Plan::new(m);
                styles.insert((plan.outline, plan.flank > 0.));
                let mut outline = Vec::new();
                for k in 0..80 {
                    let v = -m.rim - 9. + k as f32 * 0.37;
                    let p = vec2(0., v);
                    assert!(
                        (plan.height(p) - m.coast(0., v)).abs() < 0.0001,
                        "beach approach {seed}/{} {v}",
                        m.id
                    );
                }
                for i in -15..=15 {
                    for j in -15..=15 {
                        let p = vec2(i as f32 * 4., j as f32 * 4.);
                        let land = karst::carve_for(m, p.x, p.y, plan.height(p), 9) > 0.45;
                        outline.push(land);
                        if land {
                            subregions.insert(plan.sample(p).0.kind);
                        }
                    }
                }
                assert!(
                    coastlines.insert(outline),
                    "repeated coastline {seed}/{}",
                    m.id
                );
                for (k, kind) in stops.iter().enumerate() {
                    let p = xy(plan.anchors[k]);
                    assert_eq!(plan.sample(p).0.kind, *kind, "{seed}/{} {p:?}", m.id);
                    let h = karst::carve_for(m, p.x, p.y, plan.height(p), 9);
                    assert!(h > 2.5, "submerged stop {seed}/{} {p:?}", m.id);
                    if *kind == Crags {
                        assert!(h > 24.);
                    }
                }
            }
        }
        assert_eq!(styles.len(), 10);
        assert_eq!(subregions.len(), 15);
    }

    #[test]
    fn grass_and_terrain_use_the_same_tread_at_the_centre_and_verge() {
        for generator in [10, 11, 12, 13, 14] {
            for island in atoll::islands_for(693417, generator) {
                let line = trail(island, 0);
                for pair in line.windows(2) {
                    let centre = pair[0].lerp(pair[1], 0.5);
                    let side = (pair[0] - pair[1]).cross(Vec3::Y).normalize_or_zero();
                    for offset in [-2.3, -1.28, 0., 1.12, 2.37] {
                        let p = centre + side * offset;
                        assert_eq!(path_wear(island, p.x, p.z), sample(island, p.x, p.z).trail);
                    }
                }
            }
        }
    }

    #[test]
    fn mountain_circuit_and_plains_path_use_walkable_grades() {
        for seed in (0..96).chain([405, 693417, 2036, u64::MAX]) {
            for m in atoll::islands_for(seed, 9) {
                let plan = Plan::new(m);
                assert_eq!(plan.trails[6][7], plan.trails[7][0]);
                // Check all four edges of a metre-wide terrain cell under
                // the centreline. The game also checks the live player
                // capsule on the assembled (sometimes finer) triangles.
                let mut heights = std::collections::HashMap::new();
                let mut at = |i: i32, j: i32| {
                    *heights.entry((i, j)).or_insert_with(|| {
                        let (u, v) = m.local(vec3(i as f32, 0., j as f32));
                        karst::carve_for(m, u, v, plan.height(vec2(u, v)), 9)
                    })
                };
                for path in &plan.trails[6..] {
                    for pair in path.windows(2) {
                        for t in 0..=12 {
                            let q = pair[0].lerp(pair[1], t as f32 / 12.);
                            let p = m.point(q.x, q.z, 0.);
                            let (i, j) = (p.x.floor() as i32, p.z.floor() as i32);
                            let (a, b, c, d) =
                                (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                            let slope = (a - b)
                                .abs()
                                .max((a - c).abs())
                                .max((b - d).abs())
                                .max((c - d).abs());
                            assert!(
                                slope < 1.8 && a.min(b).min(c).min(d) > 0.6,
                                "{seed}/{} {q:?} grade {slope}",
                                m.id
                            );
                            assert!(plan.path(xy(q)).0 < 0.001);
                        }
                    }
                }
            }
        }
    }
}
