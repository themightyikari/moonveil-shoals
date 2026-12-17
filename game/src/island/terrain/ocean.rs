//! The resident bay ends at 256m. Beyond it, an unbroken shelf of fault
//! scarps, spur-and-groove reefs and offshore islets extends to 1024m.
//! Every tile uses a metre-spaced perimeter, including the horizon mesh.
use super::*;

const D: i32 = 64;
pub(super) const LIMIT: f32 = 1024.;
pub(super) const EDGE: f32 = 256.;

/// Staggered limestone buttresses on the flanks of the regional escarpments.
/// A broad apron rises first, then a bench and a narrower, split crown.
/// Evaluate each candidate against the *original* bed so overlapping colonies
/// cannot accumulate into a wall across the channel.
pub(super) fn buttresses(g: &Geology, x: f32, z: f32, bed: f32) -> f32 {
    let extent = x.abs().max(z.abs());
    if bed >= -4.6 || extent < 65. || extent >= 988. {
        return bed;
    }
    let cave = (x - x.clamp(39., 91.)).hypot(z - 51.);
    let dive = (x - 215.).hypot(z - 217.);
    let shelter = ramp(65., 81., extent)
        * ramp(988., 911., extent)
        * ramp(26., 39., cave)
        * ramp(14., 35., dive);
    if shelter <= 0. {
        return bed;
    }
    let s = g.salt;
    let a = noise(x, z, 13., s ^ 0xf7a6);
    let b = noise(x, z, 5.4, s ^ 0x616e);
    let c = noise(x, z, 1.86, s ^ 0x85ad);
    let xx = x + 2.1 * a + 0.67 * b;
    let zz = z - 1.1 * b + 0.31 * c;
    let mut high = bed;
    // A second, tighter set of cross-fault spurs on the southern escarpment.
    // Keep a winding deep-water sill open to the old sinkhole and trench.
    let south = ramp(65., 84., z) * ramp(203., 154., z) * ramp(172., 117., x.abs());
    for band in 0..=1 {
        if band == 1 && south == 0. {
            continue;
        }
        let (sx, sz, oz, reach) = if band == 0 {
            (53., 53., 0., 65.)
        } else {
            (29., 21., 84., 46.)
        };
        let rows = ((zz - oz - reach) / sz).ceil() as i32..=((zz - oz + reach) / sz).floor() as i32;
        for j in rows {
            let offset = if j & 1 == 0 { 0.33 } else { -0.25 };
            let cols = ((xx - reach) / sx - offset).ceil() as i32
                ..=((xx + reach) / sx - offset).floor() as i32;
            for i in cols {
                let k = key(g.seed, 0x524545465f4c4950, i, j, band);
                let u = |q: u32| ((k >> q) & 255) as f32 / 255.;
                let dx = xx - (i as f32 + offset) * sx + (u(0) - 0.5) * sx * 0.52;
                let dz = zz - oz - j as f32 * sz + (u(8) - 0.5) * sz * 0.51;
                let half = if band == 0 {
                    15. + 11. * u(16)
                } else {
                    13.5 + 6.5 * u(16)
                };
                let width = if band == 0 {
                    10.5 + 5.3 * u(24)
                } else {
                    9.1 + 3.9 * u(24)
                };
                if dx * dx + dz * dz > (half.max(width) * 1.81).powi(2) {
                    continue;
                }
                let yaw = if band == 0 {
                    u(32) * TAU
                } else {
                    TAU * 0.25 + (u(32) - 0.5) * 1.29
                };
                let (sn, cs) = yaw.sin_cos();
                let long = (dx * cs + dz * sn) / half;
                let across = (dz * cs - dx * sn) / width;
                let dist = (long * long + across * across).sqrt();
                if dist >= 1.81 {
                    continue;
                }
                let seam = u(40) * TAU;
                let bend = across + 0.15 * (4.8 * long + seam).sin() + 0.15 * b;
                let eroded = (long * long + bend * bend).sqrt() + 0.087 * b + 0.022 * c;
                let ribs = (long * 8.7 + seam + 1.7 * b).sin();
                let fractured = eroded + 0.12 * ribs;
                let style = u(48);
                let bench = -21. - 10. * style + 2.9 * a + 1.6 * b;
                let shelf = -7.6 + 3.3 * (2. * u(56) - 1.) + 1.7 * ribs + 0.98 * b + 0.46 * c;
                let foot = ramp(1.81, 0.7, dist);
                let apron = lerp(bed, bed.max(-45. + 7.8 * a + 3.7 * b), foot);
                let step = lerp(
                    apron,
                    apron.max(bench),
                    ramp(1.29, 0.61, 0.5 * dist + 0.5 * eroded),
                );
                let crest = ramp(0.99, 0.38 + 0.14 * style, fractured) * foot;
                let spur = lerp(step, step.max(shelf), crest);
                let ledge = 0.53 * (spur * 1.49 + 1.65 * b + seam).sin() + 0.16 * c;
                let top = spur + ledge * ramp(0., 3., spur - bed);
                // The old ceiling shaved metre-wide rows of vertices to
                // exactly the same height. Erode the shoulder *before*
                // rasterising the bed so roots and collision use this too.
                let height = if g.generator >= 5 {
                    crown(top, 0.58 * b + 0.27 * c + 0.15 * ribs)
                } else {
                    top.min(-4.6)
                };
                // Offshore, a spur growing out of an abyssal floor used to
                // reach almost exactly the same level as one on a shoal.
                // Leave the occasional resistant spine, but most drowned
                // reefs now end at different depths. Break one flank down
                // more than the other so adjacent spurs leave a wide saddle.
                let height = if g.generator >= 5 && band == 0 && bed < -19. {
                    let dip = ramp(-0.85, 0.92, across + 0.23 * ribs + 0.35 * a);
                    let wear = (0.12 + 0.33 * style + 0.28 * dip)
                        * ramp(230., 293., extent)
                        * ramp(-19., -49., bed);
                    #[cfg(test)]
                    let wear = if canyon_survey::BEFORE.get() {
                        0.
                    } else {
                        wear
                    };
                    let rise = (height - bed - 9.).max(0.);
                    // Very tall spines keep a remnant near the surface,
                    // instead of leaving an empty water column overhead.
                    let spine = 1. + 0.022 * (rise - 20.).max(0.);
                    height - wear * rise * ramp(0., 14., rise) / spine
                } else {
                    height
                };
                let blend = if band == 0 { 1. } else { south };
                high = high.max(lerp(bed, height, blend));
            }
        }
    }
    let throat = ramp(2.1, 9.6, (z - g.fault_line(x) - 3.1 * a).abs());
    let passage = 1. - south * (1. - throat) * ramp(-27., -58., bed);
    lerp(bed, high, shelter * passage)
}

// A smooth minimum preserves the old navigation ceiling, retains
// the natural rock below it, and varies the exposed sand with currents.
fn crown(top: f32, drift: f32) -> f32 {
    let cap = -4.87 + 0.255 * drift.clamp(-1., 1.);
    let round = (1. - (top - cap).abs() / 2.28).max(0.);
    top.min(cap) - 0.57 * round * round
}

fn outcrop(g: &Geology, x: f32, z: f32) -> f32 {
    // The eroded surface spans the streamed boundary. Evaluate the same
    // shoulder as the resident mesh on the inside of the seam.
    let bed = if g.generator >= 5 && x.abs().max(z.abs()) < 254. {
        shoulder(g, x, z, g.shore(x, z))
    } else {
        bank(g, x, z)
    };
    let rock = buttresses(g, x, z, bed);
    if g.generator >= 5 {
        super::super::lagoon::offshore(g.seed, x, z, rock)
    } else {
        rock
    }
}

// Weather a ring of the original seafloor. Taps overlap on
// adjacent vertices. Keep the source field separate from Patch so the
// result never depends on which tile, LOD or thread arrived first.
thread_local! {
    static ROCK_FIELD: std::cell::RefCell<Patch> = std::cell::RefCell::new(Patch {
        entries: vec![Cell {x: i32::MIN, z: i32::MIN, y: 0.}; CACHE * CACHE],
        tag: None,
    });
}
pub(super) fn offshore(g: &Geology, x: f32, z: f32) -> f32 {
    let base = offshore_raw(g, x, z);
    super::super::trenches::elevation(g.seed, g.generator, g.relief, x, z, base)
}
pub(super) fn offshore_raw(g: &Geology, x: f32, z: f32) -> f32 {
    let base = eroded(g, x, z);
    if g.generator >= 5 {
        let base = super::super::pacific::elevation(g.seed, x, z, base);
        let base = super::super::ruins::elevation(g.seed, x, z, base);
        let base = super::super::ember::elevation(g.seed, x, z, base);
        let base = super::super::midnight::elevation(g.seed, x, z, base);
        super::super::nacre::elevation(g.seed, x, z, base)
    } else {
        base
    }
}
// Shape the exposed platform only after the parent rock has weathered.
// Otherwise the erosion taps eat the new crowns and slump the sandy beds.
fn eroded(g: &Geology, x: f32, z: f32) -> f32 {
    let extent = x.abs().max(z.abs());
    if g.generator < 5 || extent <= 126. {
        return outcrop(g, x, z);
    }
    // Charts and landmarks query sub-metre positions. Keep those queries
    // continuous and avoid displacing integer samples for streamed tiles.
    if x.fract() != 0. || z.fract() != 0. {
        return weather(g, x, z, |i, j| outcrop(g, x + i as f32, z + j as f32));
    }
    ROCK_FIELD.with(|c| {
        let mut field = c.borrow_mut();
        let signature = Some((g.seed, g.generator, g.relief));
        if field.tag != signature {
            field.entries.fill(Cell {
                x: i32::MIN,
                z: i32::MIN,
                y: 0.,
            });
            field.tag = signature;
        }
        weather(g, x, z, |i, j| {
            let (u, v) = (x as i32 + i, z as i32 + j);
            let n = (u as usize & (CACHE - 1)) + (v as usize & (CACHE - 1)) * CACHE;
            let p = &mut field.entries[n];
            if p.x != u || p.z != v {
                *p = Cell {
                    x: u,
                    z: v,
                    y: outcrop(g, u as f32, v as f32),
                };
            }
            p.y
        })
    })
}

fn weather(g: &Geology, x: f32, z: f32, mut at: impl FnMut(i32, i32) -> f32) -> f32 {
    let y = at(0, 0);
    if y >= -0.4 || y <= -121.9 {
        return y;
    }
    // The exposed lip retreats into the uphill side. A depression can
    // never be filled, so existing swim corridors can only widen. Two
    // cross-cutting rock fabrics scallop the retreat along the escarpment.
    let mut exposure = |axis: i32, diagonal: i32, allowance: f32| {
        let mut sum = 0.;
        for (dx, dz) in [
            (axis, 0),
            (0, axis),
            (diagonal, diagonal),
            (-diagonal, diagonal),
        ] {
            for sign in [-1, 1] {
                let drop = (y - at(dx * sign, dz * sign) - allowance).max(0.);
                sum += drop * drop;
            }
        }
        (0.125 * sum).sqrt()
    };
    // Wave action cuts back the upper bank on a wider radius than the
    // sheltered deep faces. Blend the two over the continental slope.
    let surf = ramp(-57., -28., y);
    let lower = if surf < 1. { exposure(4, 3, 0.83) } else { 0. };
    let upper = if surf > 0. { exposure(6, 4, 0.95) } else { 0. };
    // Very narrow gullies can fall entirely between the wider taps.
    // Measure the nearby toe before deciding this is an unbroken bed.
    let near = exposure(3, 2, 1.54);
    if lower == 0. && upper == 0. && near == 0. {
        return y;
    }
    let a = noise(x, z, 18.6, g.salt ^ 0xab35);
    let b = noise(
        0.89 * x + 0.46 * z,
        0.47 * z - 0.24 * x,
        7.8,
        g.salt ^ 0x37e1,
    );
    let cleft = ramp(0.8, 0.14, (b + 0.42 * a).abs());
    let weak = 0.72 + 0.52 * cleft + 0.28 * a;
    let deep = lower * weak;
    let shelf = upper * weak;
    let loss = lerp(
        deep / (1. + 0.042 * deep),
        2.22 * shelf / (1. + 0.14 * shelf),
        surf,
    );
    let inland = ramp(254., 284., x.abs().max(z.abs()));
    let wet = ramp(-0.4, -6.5, y) * ramp(-121.9, -111., y);
    let old = y - inland * wet * loss;
    // Narrow crevices form where two lobes meet. A widening cut takes
    // material from the exposed face only. Reaching across the scarp
    // rather than following its local normal also catches convex lips.
    let habitat =
        ramp(126., 162., x.abs().max(z.abs())) * ramp(-3., -18., y) * ramp(-121.9, -111., y);
    if habitat == 0. {
        return old.max(-122.);
    }
    let mut max_drop = 0f32;
    let mut squared = 0.;
    for (dx, dz) in [(10, 0), (0, 10), (7, 7), (-7, 7)] {
        for sign in [-1, 1] {
            let drop = (y - at(dx * sign, dz * sign) - 4.85).max(0.);
            max_drop = max_drop.max(drop);
            squared += drop * drop;
        }
    }
    // Retain broad flats, the old deep troughs, and occasional headlands.
    // Erosion is stronger along faults. Variable resistance leaves benches
    // and narrow ridges between adjoining amphitheatres.
    let local = lerp(lower, upper, surf);
    let bare = 0.48 * max_drop + 0.52 * (0.125 * squared).sqrt();
    let run = ramp(1.12, 4., local) * ramp(0., 6., bare);
    let strength = 0.84 + 0.21 * a + 0.19 * cleft;
    let cut = bare * strength / (1. + 0.013 * bare);
    let terrace = (0.53 * (y * 0.67 + b * 1.8).sin() + 0.29 * (0.41 * y + a * 3.4).sin())
        * ramp(3., 10., bare);
    let eroded = (y - cut + terrace).min(old);
    // Remove the shoulder above the toe without touching the floor.
    // Limit the second cut so an isolated tooth can still support a fan.
    let lip = near * ramp(0.31, 1.69, near);
    let chip = 3.2 * lip / (1. + 0.21 * lip);
    let local_cut = lerp(old, old.min(y - chip), habitat);
    lerp(old, eroded, run * habitat).min(local_cut).max(-122.)
}

#[cfg(test)]
#[path = "ocean/canyon_survey.rs"]
mod canyon_survey;

#[cfg(test)]
mod retreat_tests {
    use super::*;

    #[test]
    fn steep_walls_retreat_and_the_deep_channel_stays_open() {
        let g = Geology::new(81, 5, 1);
        let cut = |slope: f32| {
            weather(&g, -432., 384., |i, j| {
                -38. + slope * (0.6 * i as f32 + 0.8 * j as f32)
            })
        };
        assert_eq!(cut(0.15), -38.);
        assert!(cut(1.) < -38. && cut(4.) < cut(1.));
        let trough = weather(&g, -432., 384., |i, j| -80. + (i * i + j * j) as f32);
        assert_eq!(trough, -80.);
    }

    #[test]
    fn a_narrow_notch_survives_beyond_its_lip() {
        let g = Geology::new(7131, 5, 1);
        let cut = |n: i32| weather(&g, 279., 73., |i, _| if i + n == 0 { -56. } else { -42. });
        assert_eq!(cut(0), -56.);
        assert!(cut(3) < -43.);
        assert_eq!(cut(14), -42.);
    }
    #[test]
    fn erosion_agrees_with_uncached_source_after_revisiting_a_seed() {
        for seed in [2036, 405, 2036] {
            let g = Geology::new(seed, 5, 1);
            for j in [-963, -765, 339, 745] {
                for i in (-970..=970).step_by(23) {
                    let (x, z) = (i as f32, j as f32);
                    let y = eroded(&g, x, z);
                    let raw = |di: i32, dj: i32| outcrop(&g, x + di as f32, z + dj as f32);
                    assert_eq!(y, weather(&g, x, z, raw));
                    assert!(y >= -122. && y <= raw(0, 0));
                }
            }
        }
    }
}

// The bank field is evaluated in world space. Two adjacent blocks share
// their subtidal ridges and volcanoes even when scheduled on other threads.
pub(super) fn bank(g: &Geology, x: f32, z: f32) -> f32 {
    let salt = g.salt;
    let a = noise(x, z, 61., salt ^ 0x41ac);
    let b = noise(x, z, 27., salt ^ 0x1342);
    let c = noise(x, z, 8.6, salt ^ 0x2042);
    let d = noise(x, z, 2.51, salt ^ 0x6363);
    let e = noise(x, z, 158., salt ^ 0xd755);
    let f = noise(x, z, 127., salt ^ 0x4f12);
    let vein = noise(x, z, 1.12, salt ^ 0x473);
    let xx = x + 23. * a + 7.3 * b + 2.5 * c;
    let zz = z + 27. * f + 6.3 * b - 1.9 * c;
    let stone = 1.26 * c + 0.68 * d + 0.18 * vein;
    let tide = g.relief.min(2) as f32;
    let raw = 0.59 * e + 0.27 * f + 0.14 * b;
    let trench = ramp(-0.18, -0.64, raw);
    let drop = ramp(0.1, -0.34, raw);
    let groove = (0.11 * xx + 0.087 * zz + 3.2 * b + 0.95 * c).sin();
    let platform = -10. + 3.42 * a + 2.92 * b + stone + 1.25 * groove;
    let mut ground = platform - 24. * drop - 63. * trench;
    let mut coast = -128f32;
    // Centers are jittered on a 208m lattice. Each may have dry rock,
    // a drowned dome or a lagoon inside the crest of an eroded volcano.
    let cell = super::super::lagoon::PITCH;
    // Each bank has a maximum support radius of 141 m, plus a random
    // centre offset of up to 83 m. Keep all contributing banks even when
    // crossing the coordinate used to choose the next group.
    let cells = |x: f32| ((x - 225.) / cell).ceil() as i32..=((x + 225.) / cell).floor() as i32;
    for j in cells(zz) {
        for i in cells(xx) {
            let k = key(g.seed, super::super::lagoon::BANKS, i, j, 0);
            let pick = |bits: u32| ((k >> bits) & 255) as f32 / 255.;
            let dx = xx - cell * i as f32 + (pick(0) - 0.5) * 166.;
            let dz = zz - cell * j as f32 + (pick(8) - 0.5) * 166.;
            if dx.abs() > 146. || dz.abs() > 146. {
                continue;
            }
            let yaw = pick(16) * TAU;
            let (s, co) = yaw.sin_cos();
            let u = (dx * co + dz * s) / (54. + 49. * pick(24));
            let v = (dz * co - dx * s) / (31. + 40. * pick(32));
            let radius = (u * u + v * v).sqrt();
            if radius >= 1.36 {
                continue;
            }
            let atoll = pick(40);
            let relief = pick(48);
            let style = pick(56);
            let bend = (style - 0.5) * 1.3 * u * u;
            let cut = v + bend * ramp(1.15, 0.74, radius);
            let w = (u * u + cut * cut).sqrt() + 0.046 * c + 0.014 * d;

            let skirt = ramp(1.36, 0.62, radius);
            let reef = -7.1 - 5.5 * w + 2.2 * a + stone * 1.2 + 1.4 * groove;
            ground = lerp(ground, ground.max(reef), skirt);
            // Windward cliff, leeward tidal flat, or a broken barrier bank.
            let crest = if atoll < 0.39 {
                let tooth = if style < 0.36 { 0.3 } else { 0.1 };
                let peak = ((u.abs() - tooth).powi(2) + cut.powi(2) * 1.45).sqrt();
                let summit = (1. - (peak * 1.51).powi(2)).max(0.);
                let shoulder = 1. - ramp(0.23 + 0.24 * style, 0.72, w);
                let cliff = ramp(-0.2, 0.7, u + 0.36 * b);
                let spire = 1. + 0.23 * (18. * v + 2.3 * b).sin() + 0.26 * b;
                let height = (1.05 + tide * 0.5) * (5. + 17. * relief) * summit.powi(3) * spire;
                -9. + height + (7. + cliff * 8.) * shoulder + stone * (0.87 + 0.75 * cliff)
            } else {
                let breach = ramp(-0.74 + 0.71 * style, -0.54 + 0.71 * style, cut + 0.29 * b);
                let rim = ramp(
                    0.18 + 0.18 * style,
                    0.047,
                    (w - (0.54 + 0.22 * style)).abs(),
                );
                -10.6 + break_height(atoll, relief, tide) * breach * rim + 1.2 * b + stone
            };
            // Blend from the supporting shelf. Dropping a thin outer
            // rim directly to abyssal depth creates implausible needles.
            coast = coast.max(lerp(ground, crest, ramp(1.36, 0.72, radius)));
        }
    }
    let shelf = ground.max(coast);
    let ridge = ramp(-29., -10., shelf) * ramp(-0.5, -7., shelf);
    let shell = 0.7 * (0.32 * x - 0.12 * z + 3.1 * b + 2. * c).sin() * ridge;
    // Keep the outer edge submerged, with a broken, curving shelf lip.
    let extent = x.abs().max(z.abs());
    let round = (x.hypot(z) - extent).min(104.);
    let falloff = ramp(926. + 53. * a + 17. * b - 0.38 * round, 1018., extent);
    lerp(shelf + shell, -118. + 1.7 * a + stone, falloff).clamp(-122., 62.)
}
fn break_height(kind: f32, relief: f32, tide: f32) -> f32 {
    if kind < 0.56 {
        8.5 + 3.5 * relief + 1.75 * tide
    } else {
        3.1 + 4.2 * relief
    }
}
// At the edge of the existing archipelago uplift the rock gradually.
// Retain a deep passage below the western wall and a branching canyon to
// the south, alongside several routes at coral-reef depth.
pub(super) fn shoulder(g: &Geology, x: f32, z: f32, y: f32) -> f32 {
    let extent = x.abs().max(z.abs());
    if extent < 125. {
        return y;
    }
    let s = g.salt;
    let a = noise(x, z, 37., s ^ 0x137);
    let b = noise(x, z, 11., s ^ 0x148);
    let delta = (x + 0.39 * z + 12. * a)
        .abs()
        .min((z - 0.22 * x + 17. * a).abs())
        .min((x - z * 1.17 + 15. * a).abs());
    let spur = ramp(43., 12., delta) * ramp(125., 159., extent);
    let ledge = -12.8 + 3.68 * a + 1.72 * b + 2.6 * (0.394 * delta + 1.26 * b).sin();
    let rim = lerp(y, y.max(ledge), spur);
    let open = bank(g, x, z);
    // Keep the old island silhouettes. Only the surrounding sea trough
    // breaks into smaller basins and channels outside the initial bay.
    let r = x.hypot(z) + 24. * a + 8. * b;
    let belt = ramp(122., 188., r) * ramp(125., 156., extent);
    let channel = ramp(-0.42, 0.27, a + 0.22 * b);
    let bank = lerp(rim, rim.max(open), belt * (0.28 + 0.72 * channel));
    let outer = ramp(161., 240., r) * ramp(125., 178., extent);
    let t = outer.max(ramp(184., 254., extent));
    let shelf = lerp(bank, open, t);
    let drainage = 1. - ramp(13., 34., (x - 215. + 3. * a).hypot(z - 217. + 2. * b));
    lerp(shelf, shelf.min(-121.51), drainage)
}

// Scalar cache per worker. A fine tile plus its halo needs 67² entries.
// The key includes the active seed, generation and coastline. No global
// terrain lock or per-frame mesh allocation for an offshore swim.
// Cover the active schools on both sides of the camera without evicting opposite sides of the reef.
const CACHE: usize = 256;
#[derive(Clone, Copy)]
struct Cell {
    x: i32,
    z: i32,
    y: f32,
}
struct Patch {
    entries: Vec<Cell>,
    tag: Option<(u64, u32, u32)>,
}
thread_local! {
    static PATCH:std::cell::RefCell<Patch>=std::cell::RefCell::new(Patch{
        entries:vec![Cell{x:i32::MIN,z:i32::MIN,y:0.};CACHE*CACHE],tag:None
    });
}
fn cached<T>(geo: &Geology, f: impl FnOnce(&mut Patch) -> T) -> T {
    PATCH.with(|p| {
        let mut cells = p.borrow_mut();
        let signature = Some((geo.seed, geo.generator, geo.relief));
        if cells.tag != signature {
            if cells.tag.is_some() {
                cells.entries.fill(Cell {
                    x: i32::MIN,
                    z: i32::MIN,
                    y: 0.,
                });
            }
            cells.tag = signature;
        }
        f(&mut cells)
    })
}
// Take the shorter diagonal on a folded reef. Terrain contacts, low-level
// sweeps and the mesh must agree at every point, not just grid vertices.
#[inline]
pub(super) fn turn(g: &Geology, [a, b, c, d]: [f32; 4]) -> bool {
    g.generator >= 5 && (b - d).abs() < (a - c).abs()
}
#[inline]
fn faces(g: &Geology, [a, b, c, d]: [Vec3; 4]) -> [[Vec3; 3]; 2] {
    if turn(g, [a.y, b.y, c.y, d.y]) {
        [[a, b, d], [b, c, d]]
    } else {
        [[a, b, c], [a, c, d]]
    }
}
impl Patch {
    #[inline]
    fn y(&mut self, g: &Geology, x: i32, z: i32) -> f32 {
        let slot =
            &mut self.entries[(x as usize & (CACHE - 1)) + (z as usize & (CACHE - 1)) * CACHE];
        if slot.x != x || slot.z != z {
            *slot = Cell {
                x,
                z,
                y: offshore(g, x as f32, z as f32),
            };
        }
        slot.y
    }
    fn point(&mut self, g: &Geology, x: i32, z: i32) -> Vec3 {
        vec3(x as f32, self.y(g, x, z), z as f32)
    }
    fn sample(&mut self, g: &Geology, x: f32, z: f32) -> f32 {
        let i = x.floor() as i32;
        let j = z.floor() as i32;
        let dx = x - i as f32;
        let dz = z - j as f32;
        let a = self.y(g, i, j);
        let c = self.y(g, i + 1, j + 1);
        let b = self.y(g, i, j + 1);
        let d = self.y(g, i + 1, j);
        if turn(g, [a, b, c, d]) {
            if dx + dz <= 1. {
                a + (b - a) * dz + (d - a) * dx
            } else {
                c + (b - c) * (1. - dx) + (d - c) * (1. - dz)
            }
        } else if dz >= dx {
            a + (b - a) * dz + (c - b) * dx
        } else {
            a + (d - a) * dx + (c - d) * dz
        }
    }
}
pub(super) fn sample(g: &Geology, x: f32, z: f32) -> f32 {
    cached(g, |p| p.sample(g, x, z))
}

pub(super) fn bed_contact(g: &Geology, x: f32, z: f32) -> (Vec3, Vec3) {
    cached(g, |patch| {
        // Use the outward cell on the western and northern resident edges.
        let cell = |v: f32| {
            if v == -EDGE || v == LIMIT {
                v as i32 - 1
            } else {
                v.floor() as i32
            }
        };
        let i = cell(x);
        let j = cell(z);
        let a = patch.point(g, i, j);
        let c = patch.point(g, i + 1, j + 1);
        let b = patch.point(g, i, j + 1);
        let d = patch.point(g, i + 1, j);
        let n = if turn(g, [a.y, b.y, c.y, d.y]) {
            if (z - j as f32) + (x - i as f32) <= 1. {
                (b - a).cross(d - a)
            } else {
                (c - b).cross(d - b)
            }
        } else if z - j as f32 >= x - i as f32 {
            (b - a).cross(c - a)
        } else {
            (c - a).cross(d - a)
        };
        (vec3(x, patch.sample(g, x, z), z), n.normalize())
    })
}
pub(super) fn visit_faces(g: &Geology, i: i32, j: i32, mut visit: impl FnMut([Vec3; 3], Vec3)) {
    for z in j * D..(j + 1) * D {
        for x in i * D..(i + 1) * D {
            let [a, b, c, d] = cached(g, |patch| {
                [
                    patch.point(g, x, z),
                    patch.point(g, x, z + 1),
                    patch.point(g, x + 1, z + 1),
                    patch.point(g, x + 1, z),
                ]
            });
            for [p, q, r] in faces(g, [a, b, c, d]) {
                visit([p, q, r], (q - p).cross(r - p).normalize());
            }
        }
    }
}

fn vertex(g: &Geology, patch: &mut Patch, i: i32, j: i32) -> Point {
    let p = patch.point(g, i, j);
    let [x, y, z] = p.to_array();
    let west = patch.y(g, i - 1, j);
    let east = patch.y(g, i + 1, j);
    let south = patch.y(g, i, j - 1);
    let north = patch.y(g, i, j + 1);
    let n = vec3(west - east, 2., south - north).normalize();
    // Signed local curvature is zero on planar slopes. Neighbour samples
    // extend across tile borders for the same occlusion at every LOD.
    let hollow = if g.generator >= 5 {
        let curve = 0.25 * (east + west + north + south) - y;
        (curve * n.y * 1.43).clamp(-0.22, 1.)
    } else {
        0.
    };
    let stripe = noise(x, z, 4.2, g.salt ^ 0x9861);
    let chalk = noise(x, z, 43., g.salt ^ 0x4776);
    let tint = noise(x, z, 175., g.salt ^ 0x11c7);
    let mut bare = ramp(0.92, 0.65, n.y + 0.05 * stripe).max(ramp(-13., -50., y));
    let turf = ramp(1.2, 3.5, y + stripe) * ramp(0.68, 0.84, n.y);
    let mut sand = vec3(0.75, 0.69, 0.83).lerp(vec3(1., 0.88, 0.64), 0.5 + 0.5 * tint);
    let mut reef = stone(p).lerp(vec3(0.38, 0.23, 0.25), ramp(-0.14, 0.7, chalk) * 0.43);
    if g.generator >= 5 {
        let opal = super::super::nacre::sample(g.seed, p);
        if opal.region > 0. {
            let band = (3.53 * y + 2.1 * stripe + 1.41 * chalk).sin();
            let wash = ramp(-0.54, 0.68, 0.42 * band + 0.62 * stripe);
            let slate = vec3(0.13, 0.105, 0.24).lerp(vec3(0.32, 0.23, 0.46), wash);
            let calcite = vec3(0.14, 0.32, 0.48).lerp(vec3(0.31, 0.6, 0.73), wash);
            reef = reef.lerp(slate.lerp(calcite, 0.45 * opal.cavern + 0.2 * opal.bowl), opal.region);
            let shell = vec3(0.47, 0.44, 0.68).lerp(vec3(0.84, 0.84, 0.92), wash);
            sand = sand.lerp(shell, opal.region);
            bare = lerp(bare, ramp(0.99, 0.64, n.y).max(0.12 + 0.55 * opal.cavern + 0.38 * opal.shelf), opal.region);
        }
        let basin = super::super::midnight::sample(g.seed, p);
        if basin.region > 0. {
            let layer = (2.63 * y + 1.32 * stripe + 2.08 * chalk).sin();
            let seam = ramp(-0.61, 0.78, layer * 0.54 + 0.56 * stripe);
            let shale = vec3(0.105, 0.102, 0.183).lerp(vec3(0.217, 0.328, 0.439), seam);
            let glass = vec3(0.241, 0.235, 0.463).lerp(vec3(0.149, 0.533, 0.62), seam);
            reef = reef.lerp(shale.lerp(glass, basin.cavern * 0.73), basin.region);
            let clay = vec3(0.36, 0.36, 0.54).lerp(vec3(0.638, 0.661, 0.761), seam);
            let silt = clay.lerp(vec3(0.624, 0.684, 0.627), basin.shell * 0.5);
            sand = sand.lerp(silt, basin.region);
            let bared = ramp(0.99, 0.64, n.y).max(0.12 + 0.68 * basin.cavern);
            bare = lerp(bare, bared, basin.region);
        }
        let fault = super::super::ember::sample(g.seed, p);
        if fault.region > 0. {
            let band = (y * 2.96 + 0.95 * chalk + 1.72 * stripe).sin();
            let shelf = ramp(-0.52, 0.78, 0.5 * band + 0.5 * stripe + 0.32 * chalk);
            let iron = vec3(0.112, 0.078, 0.068).lerp(vec3(0.49, 0.183, 0.082), shelf);
            let cold = vec3(0.066, 0.062, 0.096).lerp(vec3(0.177, 0.236, 0.283), shelf);
            let ash = cold.lerp(iron, 0.64 * fault.vents + 0.18 * (1. - fault.dormant));
            let basalt =
                ash.lerp(vec3(0.29, 0.059, 0.027), fault.lava) * (1. + 0.21 * stripe + 0.11 * band);
            reef = reef.lerp(basalt, fault.region);
            let brimstone =
                vec3(0.35, 0.30, 0.245).lerp(vec3(0.74, 0.53, 0.16), fault.vents * shelf);
            sand = sand.lerp(brimstone, fault.region);
            bare = lerp(
                bare,
                0.71 + 0.28 * ramp(0.2, 0.86, shelf + fault.lava),
                fault.region,
            );
        }
        let city = super::super::ruins::sample(g.seed, p);
        if city.region > 0. {
            // The warm silt gathers in the hollows between the ruins.
            // Travertine is stained green where the current scours the rock.
            let pad = city.court.max(city.street).max(city.monument);
            let patina = ramp(
                -0.67,
                0.77,
                stripe + 0.48 * chalk + 0.29 * (1.1 * y + stripe).sin(),
            );
            let travertine = vec3(0.71, 0.52, 0.31).lerp(vec3(0.22, 0.42, 0.34), patina);
            reef = reef.lerp(
                travertine * (0.78 + 0.18 * chalk + 0.17 * stripe),
                0.77 * city.region,
            );
            let sediment = vec3(0.74, 0.59, 0.39).lerp(vec3(0.99, 0.86, 0.63), city.dune);
            sand = sand.lerp(sediment, 0.86 * city.region);
            let rim = (1. - pad) * city.region * ramp(0.99, 0.65, n.y);
            bare = lerp(bare.max(rim), 0., pad * ramp(0.76, 0.96, n.y));
        }
        let shelf = super::super::pacific::sample(g.seed, p);
        if shelf.reef > 0. {
            // Fine suspended lime settles on the lee side of the terrace.
            // The bands on the face follow the strata rather than the grid.
            let ledge = shelf.tower.max(shelf.drop);
            let band = (0.67 * y + 1.45 * stripe + chalk).sin();
            let stain = ramp(-0.75, 0.84, stripe + 0.42 * band);
            let chalky = vec3(0.51, 0.53, 0.49).lerp(vec3(0.42, 0.29, 0.22), stain);
            let limestone = chalky * (0.90 + 0.19 * band + 0.14 * chalk);
            reef = reef.lerp(limestone, 0.69 * ledge);
            sand = sand.lerp(vec3(0.99, 0.925, 0.81), 0.86 * shelf.sand);
            bare = lerp(
                bare.max(0.82 * ledge),
                0.,
                shelf.sand * ramp(0.73, 0.96, n.y),
            );
        }
    }
    let color = sand.lerp(reef, bare).lerp(vec3(0.24, 0.41, 0.15), turf)
        * (0.95 + 0.12 * stripe + 0.12 * chalk);
    let mat = if turf > 0.45 {
        GRASS
    } else if g.generator >= 5 {
        ramp(0.08, 0.90, bare)
    } else if bare > 0.4 {
        ROCK
    } else {
        SAND
    };
    Point {
        p,
        n,
        color,
        mat,
        ao: (0.77 + 0.2 * n.y - 0.28 * hollow).min(1.),
    }
}
pub(super) fn blend(g: &Geology, p: &mut Point) {
    let d = p.p.x.abs().max(p.p.z.abs());
    if d < 225. {
        return;
    }
    let q = cached(g, |patch| {
        vertex(g, patch, p.p.x.round() as i32, p.p.z.round() as i32)
    });
    if d >= EDGE {
        *p = q;
        return;
    }
    let w = ramp(225., 255., d);
    p.color = p.color.lerp(q.color, w);
    p.ao = lerp(p.ao, q.ao, w);
    p.n = p.n.lerp(q.n, ramp(253., 255., d)).normalize_or_zero();
    if w > 0.5 {
        p.mat = q.mat;
    }
}
pub(super) fn tile(g: &Geology, i: i32, j: i32, detail: bool) -> Mesh {
    let mut mesh = Mesh::default();
    let valid = -16..16;
    let core = -4..4;
    if g.generator < 4
        || !valid.contains(&i)
        || !valid.contains(&j)
        || core.contains(&i) && core.contains(&j)
    {
        return mesh;
    }
    let at = |x: i32, z: i32| (z * (D + 1) + x) as usize;
    // A four-metre fan keeps the distant reef edges in register with
    // the one-metre field without changing swimmer contact geometry.
    let fan = if g.generator >= 5 { 4i32 } else { 8 };
    let mut ids = [u32::MAX; 65 * 65];
    cached(g, |patch| {
        for z in 0..=D {
            for x in 0..=D {
                if detail
                    || x == 0
                    || z == 0
                    || x == D
                    || z == D
                    || (x % fan == 0 && z % fan == 0)
                    || (x % fan == fan / 2 && z % fan == fan / 2)
                {
                    let q = vertex(g, patch, i * D + x, j * D + z);
                    ids[at(x, z)] = mesh.v(q.p, q.n, q.color, q.mat, q.ao);
                }
            }
        }
    });
    if detail {
        for z in 0..D {
            for x in 0..D {
                let a = ids[at(x, z)];
                let quad = [a, a + 65, a + 66, a + 1];
                if turn(g, quad.map(|k| mesh.vtx[k as usize].p[1])) {
                    mesh.tri(a, a + 65, a + 1);
                    mesh.tri(a + 65, a + 66, a + 1);
                } else {
                    mesh.quad(a, a + 65, a + 66, a + 1);
                }
            }
        }
    } else {
        // A single metre-spaced border shared by every LOD combination.
        // At the rim each coarse cell fans out to the fine edge vertices.
        for z in (0..D).step_by(fan as usize) {
            for x in (0..D).step_by(fan as usize) {
                let center = ids[at(x + fan / 2, z + fan / 2)];
                for (u, v, dx, dz, edge) in [
                    (x, z, 0, 1, x == 0),
                    (x, z + fan, 1, 0, z + fan == D),
                    (x + fan, z + fan, 0, -1, x + fan == D),
                    (x + fan, z, -1, 0, z == 0),
                ] {
                    let step = if edge { 1 } else { fan };
                    let mut prev = ids[at(u, v)];
                    for k in 1..=fan / step {
                        let next = ids[at(u + k * step * dx, v + k * step * dz)];
                        mesh.tri(center, prev, next);
                        prev = next;
                    }
                }
            }
        }
    }
    mesh
}
pub(super) fn sphere_clear(g: &Geology, p: Vec3, r: f32) -> bool {
    cached(g, |patch| {
        let low = p.y - r;
        if p.x.abs().max(p.z.abs()) >= EDGE && patch.sample(g, p.x, p.z) >= low {
            return false;
        }
        let x0 = (p.x - r).floor() as i32;
        let x1 = (p.x + r).floor() as i32;
        for j in (p.z - r).floor() as i32..=(p.z + r).floor() as i32 {
            let mut a = patch.point(g, x0, j);
            let mut b = patch.point(g, x0, j + 1);
            for i in x0..=x1 {
                let c = patch.point(g, i + 1, j + 1);
                let d = patch.point(g, i + 1, j);
                // Each corner's scalar elevation bounds the two triangles.
                // Skip a quad in a single comparison in deep water.
                if a.y.max(b.y).max(c.y).max(d.y) >= low
                    && !((-256..256).contains(&i) && (-256..256).contains(&j))
                    && faces(g, [a, b, c, d])
                        .into_iter()
                        .any(|[u, v, w]| p.distance_squared(nearest(p, u, v, w)) <= r * r)
                {
                    return false;
                }
                a = d;
                b = c;
            }
        }
        true
    })
}

pub(super) fn resolve(g: &Geology, mut p: Vec3, r: f32) -> Vec3 {
    cached(g, |patch| {
        if p.x.abs().max(p.z.abs()) >= EDGE {
            p.y = p.y.max(patch.sample(g, p.x, p.z) + r);
        }
        // Alternating normals at split crowns can converge slowly when
        // the sphere touches both walls. Flat water exits on pass one.
        for _ in 0..18 {
            let old = p;
            for j in (old.z - r).floor() as i32..=(old.z + r).floor() as i32 {
                for i in (old.x - r).floor() as i32..=(old.x + r).floor() as i32 {
                    if (-256..256).contains(&i) && (-256..256).contains(&j) {
                        continue;
                    }
                    let a = patch.point(g, i, j);
                    let b = patch.point(g, i, j + 1);
                    let c = patch.point(g, i + 1, j + 1);
                    let d = patch.point(g, i + 1, j);
                    for [a, b, c] in faces(g, [a, b, c, d]) {
                        if p.y - r > a.y.max(b.y).max(c.y) {
                            continue;
                        }
                        let v = p - nearest(p, a, b, c);
                        let ds = v.length_squared();
                        if ds < r * r {
                            let n = (b - a).cross(c - a).normalize_or_zero();
                            if ds < 1e-10 || v.dot(n) < -1e-5 {
                                p += n * (r - v.dot(n));
                            } else {
                                p += v * (r / ds.sqrt() - 1.);
                            }
                        }
                    }
                }
            }
            if p.distance_squared(old) < 1e-10 {
                break;
            }
        }
        p
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    // Check the actual mesh, with the same signed coordinates and palette
    // delivered to the renderer. Include the corners of the resident bay.
    #[test]
    fn horizon_stitches_to_detailed_water_and_the_resident_bay() {
        use std::collections::HashMap;
        let field = field();
        let g = &field.geo;
        if g.generator < 4 {
            return;
        }
        let mut borders = HashMap::new();
        for q in field.v.iter().take_while(|q| q.p.z <= EDGE) {
            let [x, _, z] = q.p.to_array();
            if x.abs().max(z.abs()) == EDGE {
                assert_eq!(x, x.round());
                assert_eq!(z, z.round());
                borders.insert(
                    (x as i32, z as i32),
                    (
                        q.p.to_array(),
                        q.n.to_array(),
                        q.color.to_array(),
                        q.mat,
                        q.ao,
                    ),
                );
            }
        }
        assert_eq!(borders.len(), 2048);
        for (i, j) in [
            (-5, -5),
            (-4, -5),
            (-5, -4),
            (3, 4),
            (4, 3),
            (4, 4),
            (-15, 14),
            (-16, 14),
            (15, -16),
        ] {
            for detail in [true, false] {
                let m = tile(g, i, j, detail);
                let mut count = 0;
                for q in &m.vtx {
                    let [x, _, z] = q.p;
                    if (x as i32) % D == 0 || (z as i32) % D == 0 {
                        let v = (q.p, q.n, q.col, q.mat, q.aux);
                        if let Some(other) = borders.insert((x as i32, z as i32), v) {
                            assert_eq!(v, other);
                        }
                        count += 1;
                    }
                }
                assert_eq!(count, 4 * D);
                let mut area = 0.;
                for tri in m.idx.chunks_exact(3) {
                    let p = |i: usize| Vec3::from(m.vtx[tri[i] as usize].p);
                    let (a, b, c) = (p(0), p(1), p(2));
                    let twice = (b - a).cross(c - a).y;
                    assert!(twice > 0.);
                    area += twice * 0.5;
                    if detail {
                        let q = a * 0.25 + b * 0.5 + c * 0.25;
                        assert!((sample(g, q.x, q.z) - q.y).abs() < 4e-5);
                    }
                }
                assert_eq!(area, (D * D) as f32);
            }
        }
        for (i, j) in [(-4, -4), (3, 3), (16, 0), (0, -17)] {
            assert!(tile(g, i, j, true).idx.is_empty());
        }
    }

    #[test]
    fn crest_is_continuous_below_swimming_clearance() {
        for drift in [-1., 0., 1.] {
            let mut last = crown(-10., drift);
            for i in 1..=1400 {
                let h = -10. + 0.01 * i as f32;
                let y = crown(h, drift);
                assert!(y <= h.min(-4.6));
                assert!(y >= last - 1e-5 && y - last < 0.0101);
                last = y;
            }
        }
        assert!((crown(-1., -0.5) - crown(-1., 0.5)).abs() > 0.2);
    }

    #[test]
    fn camera_and_animal_contacts_across_signed_tiles() {
        let g = Geology::new(1317, 4, 2);
        for i in -15..=15 {
            for d in [-0.125, 0., 0.125] {
                let x = (i * D) as f32 + d;
                for (x, z) in [(x, -601.25), (-698.75, x), (x, 565.25), (814.5, x)] {
                    let bed = sample(&g, x, z);
                    for radius in [0.27, 0.52, 1.12] {
                        let p = resolve(&g, vec3(x, bed + 0.018, z), radius);
                        assert!(p.y >= sample(&g, p.x, p.z) + radius - 0.001);
                        assert!(resolve(&g, p, radius).distance(p) < 0.002);
                    }
                }
            }
        }
    }

    #[test]
    fn steep_edges_resolve_against_both_meshes() {
        let f = field();
        if f.geo.generator < 4 {
            return;
        }
        for lat in (-245..=245).step_by(3) {
            for d in [-0.35, 0.35] {
                let a = lat as f32;
                let b = EDGE + d;
                for (x, z) in [(a, b), (b, a), (a, -b), (-b, a)] {
                    let bed = f.sample(x, z, f.ground_end);
                    for r in [0.27, 0.52, 1.12] {
                        let p = f.resolve(vec3(x, bed + r - 0.08, z), r);
                        assert!(p.y >= f.sample(p.x, p.z, f.ground_end) + r - 0.001);
                        assert!(p.distance(f.resolve(p, r)) < 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn switching_seeds_evicts_height_samples_on_each_worker() {
        let probe = |seed, relief| {
            let g = Geology::new(seed, 4, relief);
            std::array::from_fn::<_, 64, _>(|i| {
                sample(&g, (-915 + i as i32 * 28) as f32 + 0.15, 414.25).to_bits()
            })
        };
        let expected = probe(2036, 1);
        assert_ne!(expected, probe(1317, 0));
        assert_eq!(expected, probe(2036, 1));
        assert_eq!(
            expected,
            std::thread::spawn(move || probe(2036, 1)).join().unwrap()
        );
    }
}
