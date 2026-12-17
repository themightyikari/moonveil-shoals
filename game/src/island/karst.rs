//! Seeded limestone passages below the high side of each island. The carve,
//! shell, plant reservations and walking routes share one plan in metres.
use super::{atoll::Island, terrain, walking, Vec3};
use crate::util::{lerp, smoothstep as ramp};

// The low three bits identify the topology. The other five rolls change
// bends, hydraulic width, ceiling heights and the position of side rooms.
// The addresses do not consume the islands' terrain or wildlife RNG.
fn roll(m: Island, bit: u32) -> f32 {
    ((m.cave >> bit) & 31) as f32 * (2. / 31.) - 1.
}
fn plan(m: Island) -> u32 {
    m.cave & 7
}
pub(super) fn layout(m: Island) -> &'static str {
    match plan(m) {
        1 => "Bell chamber",
        2 => "River loop",
        3 => "Twin chambers",
        4 => "Pillar arcade",
        5 => "Braided galleries",
        _ => "Original galleries",
    }
}

// The broken side of the reef switches independently between channels.
// Leave the survey line in open water. Expand the roof and excavate the
// floor from the same lateral profile so the side bays have real volume.
pub(super) fn reef(m: Island, west: bool) -> (f32, f32) {
    let right = if west {
        m.cave & (1 << 28)
    } else {
        m.cave & (1 << 29)
    };
    let side = if right != 0 { 1. } else { -1. };
    let pivot = if west {
        -36.8 + 4.87 * roll(m, 18)
    } else {
        31.6 + 4.15 * roll(m, 23)
    };
    // Dissolve the wider bay on the outside of the meander. Reserve
    // the opposite bank for the floor of the walkable upper galleries.
    let bend = m.stream(pivot);
    let side = if bend.abs() > 2.45 {
        -bend.signum()
    } else {
        side
    };
    (pivot, side)
}
pub(super) fn side_bay(m: Island, u: f32, hand: f32) -> f32 {
    if m.cave == 0 || u.abs() < 17. || u.abs() > 53. {
        return 0.;
    }
    let (x, sign) = reef(m, u < 0.);
    let outer = hand * sign > 0.;
    let shift = if outer {
        0.
    } else if u < 0. {
        5.8
    } else {
        -6.7
    };
    let span = match plan(m) {
        1 => 11.3,
        2 => 8.3,
        3 => 12.,
        4 => 12.9,
        _ => 14.2,
    };
    let lobe = ramp(span, span * 0.34, (u - x - shift).abs());
    let taper = ramp(24., 28., u.abs()) * ramp(50., 45., u.abs());
    let amplitude = if outer {
        4.91 + 0.78 * roll(m, 3)
    } else if matches!(plan(m), 3 | 5) {
        3.31
    } else {
        1.21
    };
    lobe * amplitude * taper
}
fn flood_floor(m: Island, u: f32, side: f32) -> f32 {
    let bay = side_bay(m, u, side);
    if bay == 0. {
        return 0.;
    }
    ramp(0., 1.35, bay) * ramp(bay + 5.7, bay + 2.8, side.abs())
}

/// Centre of the side chamber facing the second chamber of the shrine.
/// The inner and outer galleries stay on opposite sides of the central
/// walking line and cannot move into the old diving quay.
pub(super) fn transept(m: Island) -> (f32, f32) {
    let x = match plan(m) {
        1 | 3 | 4 => 19.6 + 1.6 * roll(m, 8),
        _ => 48.4 + 2.4 * roll(m, 8),
    };
    (x, -loop_side(m) * (20.55 + 1.35 * roll(m, 13)))
}
// Signed distance to the excavated side galleries. The network can end
// in a bell chamber, return to the river, or form a long bypass. Make
// the same cut in the sill, ceiling, reservations and physical banks.
fn annex(m: Island, u: f32, v: f32) -> f32 {
    if m.cave == 0 || u < 10. || u > 64. || v.abs() > 39. {
        return -100.;
    }
    let (x, z) = transept(m);
    let d = v * loop_side(m);
    let bend = (u * 0.36 + m.phase).cos() * 0.59;
    let gate = (v - z - bend).hypot(u - u.clamp(x.min(32.), x.max(32.)));
    let room = match plan(m) {
        1 => 6.8 - ((u - x) * 0.93).hypot((v - z) * 0.68),
        2 => 5.5 - ((u - x) * 0.89).hypot((v - z) * 1.01),
        3 => 4.5 - (u - x).hypot((v - z) * 0.86),
        4 => 4.9 - ((u - x) * 1.08).hypot((v - z) * 0.71),
        _ => 6.2 - ((u - x) * 0.81).hypot((v - z) * 0.93),
    };
    let wall = room.max(3.17 - gate);
    let throat = (u - x - 0.84 * (0.37 * v + m.phase).cos()).hypot(d - d.clamp(-z.abs(), 0.));
    let passage = match plan(m) {
        2 | 5 => wall.max(3.61 - throat),
        3 => {
            // Branch through to a second chamber on the far side.
            let far = 5.34 - ((u - 47.) * 0.94).hypot((d + 18.6) * 0.72);
            let link = 3.15 - (d + 19.2 - bend).hypot(u - u.clamp(32., 47.));
            wall.max(link).max(far)
        }
        4 => {
            // Arc back to the other staircase around a solid pier.
            let bridge = 3.15 - (d - 20.7 + bend).hypot(u - u.clamp(x, 32.));
            let side =
                (u - x + 0.88 * (v * 0.27 - m.phase).sin()).hypot(d - d.clamp(-z.abs(), 20.7));
            wall.max(3.29 - side).max(bridge)
        }
        _ => wall,
    };
    passage + 0.24 * (u * 0.91 + v * 0.73).sin()
}

// The inner chambers follow a tilted fracture. Flatten the two axial
// sections carrying ruins and bend back to the outside trail at both doors.
pub(super) fn axis(m: Island, v: f32) -> f32 {
    let side = (v * 0.11).clamp(-1., 1.);
    let offset = (m.phase + 0.88 * side).sin() * 1.45;
    let bend = (m.phase - 0.55 * v).cos() * 0.85 * ramp(30., 35., v.abs());
    let old = 32. + (offset + bend) * ramp(39., 30., v.abs());
    if m.cave == 0 {
        return old;
    }
    // Keep the gateway and its two pairs of stone pilasters aligned.
    let deflect = roll(m, 3) * 3.06 * (v * 0.14 + 0.31 * m.phase).sin();
    old + deflect * ramp(7.9, 12., v.abs()) * ramp(22., 12., v.abs())
}
fn loop_side(m: Island) -> f32 {
    if m.id == 0 {
        1.
    } else {
        -1.
    }
}
pub(super) fn return_axis(m: Island, v: f32) -> f32 {
    let old = 46.7 + 0.67 * (v * 0.46 + m.phase).cos();
    if m.cave == 0 {
        return old;
    }
    old + (1.1 + 2.8 * roll(m, 18)) * ramp(6., 13., v.abs()) * ramp(22., 14., v.abs())
}

// A positive value is inside the gallery. The return gallery surrounds
// a natural pier between the main axis and a second landing in the pool.
fn dry(m: Island, u: f32, v: f32) -> f32 {
    let a = v.abs();
    let hall = ramp(10., 15., a) * ramp(34., 29.9, a);
    let relief = (m.phase + v * 0.53).sin() * 0.39 + (v * 1.4).cos() * 0.17;
    let throat = lerp(4.57, 8.16, hall) + relief - (u - axis(m, v)).abs();
    let d = v * loop_side(m);
    let crossing =
        3.6 + 0.4 * (u * 0.57 + m.phase).sin() - (d - 21.).hypot((u - u.clamp(34., 46.7)) * 0.9);
    let link = 3.35 + 0.42 * (v * 0.76 + m.phase).sin()
        - (u - return_axis(m, v)).hypot(d - d.clamp(0., 21.));
    let original = throat.max(crossing).max(link);
    if m.cave == 0 {
        return original;
    }
    let billow = ramp(8., 14., a) * ramp(34., 27., a);
    let flanks = match plan(m) {
        1 => -1.71 + 0.64 * (v * 0.83).cos(),
        2 => 1.97 * (v * 0.34 + m.phase).sin(),
        3 => 2.13 * ramp(3., 6., (v + 21. * loop_side(m)).abs()) - 0.75,
        4 => -1.44 * (v * 0.48).sin(),
        _ => 1.45 + 0.91 * (v * 0.22).cos(),
    };
    (throat + billow * flanks)
        .max(crossing)
        .max(link)
        .max(annex(m, u, v))
}
pub(super) fn flooded_width(m: Island, u: f32) -> f32 {
    m.width(u) + 1.95 + 1.46 * ramp(16., 2., (u.abs() - 35. - m.phase.cos() * 5.).abs())
}
fn width(m: Island, u: f32) -> f32 {
    let mouth = 6.7 + 0.56 * (u * 0.6 + m.phase).sin();
    mouth + ramp(16., 25., u) * ramp(55., 44., u) * (2.63 + 0.65 * (u * 0.29 - m.phase).cos())
}
fn wet(m: Island, u: f32, v: f32) -> f32 {
    width(m, u) - (v - m.stream(u)).abs()
}

// The tilted fracture opens on a path beside the old court, crosses the
// drowned river, and winds up to the rainforest on the far side. Arguments
// are in island space. Its endpoints coincide with vertices on trails 2/1.
pub(super) fn west_axis(m: Island, v: f32) -> f32 {
    let d = loop_side(m) * v;
    let fork = -16.9 + 1.72 * (0.19 * v + m.phase).sin() + (0.29 * v - m.phase).cos();
    let u = lerp(fork, -15., ramp(14., 27., d));
    let old = lerp(u, -19. + 2.2 * (m.phase * 2.17).cos(), ramp(-19., -39., d));
    if m.cave == 0 {
        return old;
    }
    let offset = (v * 0.18 + roll(m, 18) * 2.9).sin() * (1.92 + roll(m, 13));
    old + offset * ramp(5., 13., d.abs()) * ramp(24., 15., d.abs())
}
fn side_pass(m: Island, u: f32, v: f32) -> f32 {
    let d = -loop_side(m) * v;
    let x = if m.cave == 0 {
        -31.2
    } else {
        -29.7 + 2.7 * roll(m, 13)
    };
    let turn = if m.cave == 0 {
        12.85
    } else {
        13.76 + 1.62 * roll(m, 8)
    };
    let side = x + 1.34 * (m.phase + 0.26 * v).sin();
    let meander = turn + 0.88 * (0.26 * u - m.phase).cos();
    let throat = (u - side).hypot(d - d.clamp(0., turn));
    let cross = (d - meander).hypot(u - u.clamp(x, -16.9));
    let old = 3.0 + 0.27 * (m.phase + 0.72 * u + 0.61 * v).cos() - throat.min(cross);
    if m.cave == 0 {
        return old;
    }
    match plan(m) {
        1 | 5 => {
            // A second mouth on the warmer bank, with its own landing.
            let quay = (u - x - 1.34 * (m.phase + 0.26 * v).sin()).hypot(d - d.clamp(-14.7, 0.));
            let link = (d + 14.7 + 0.96 * (0.36 * u).cos()).hypot(u - u.clamp(x, -16.9));
            old.max(3.05 - quay.min(link))
        }
        3 => old.max(5.42 - ((u - x) * 0.84).hypot((d - turn) * 1.13)),
        _ => old,
    }
}
fn west(m: Island, u: f32, v: f32) -> f32 {
    let bank = 3.6
        + 1.1 * ramp(5., 17., v.abs())
        + 0.39 * (0.57 * v + m.phase).sin()
        + 1.1 * ramp(10., 2., (v * loop_side(m) + 19.).abs());
    let d = v * loop_side(m);
    let bank = if m.cave == 0 {
        bank
    } else {
        let large = match plan(m) {
            1 => 4.5,
            2 => 1.7,
            3 => -1.25,
            4 => 2.8,
            _ => -0.57,
        };
        let delta = large * ramp(11., 2.4, (d + 17.3).abs())
            + 2.4 * ramp(7., 0.8, (d - 14.).abs()) * roll(m, 23);
        (bank + delta).max(3.5)
    };
    let stair = (bank - (u - west_axis(m, v)).abs())
        .min(28.5 - d)
        .min(42. + d);
    let cave = stair.max(side_pass(m, u, v));
    // The bell-shaped western chamber can be wide. Leave an abutment
    // between its eastern lip and the shored-up diving quay.
    if m.cave == 0 {
        cave
    } else {
        cave.min(-8.2 - u)
    }
}
fn bed(m: Island, u: f32, v: f32) -> f32 {
    let d = v * loop_side(m);
    let a = v.abs();
    let tread = 1.78 + 2.85 * ramp(13.6, 29., d) + 3.87 * ramp(-15., -41., d);
    let river = -9.45 + 0.45 * (u * 0.33 + m.phase).cos();
    let landing = lerp(river, -1.58, ramp(3.85, 7.33, a));
    lerp(landing, tread, ramp(7.33, 14.25, a)) + 0.066 * (u * 0.8 + v * 0.95).cos()
}
fn channel(m: Island, u: f32, v: f32) -> f32 {
    use super::atoll::Form::*;
    let n = 1.24 * (u * 0.32 + m.phase).sin() + 0.77 * (v * 0.69 - u * 0.56).cos();
    let sea = (v - m.stream(u)).abs();
    match m.form() {
        Sound => 10.2 + 8.5 * ramp(-22., -51., u) + 1.8 * n - sea,
        Narrows => 4.7 + 3.3 * ramp(0., 11., (u * 0.64).sin().abs() * 12.) + 0.55 * n - sea,
        Cape => {
            9.1 + 5.7 * ramp(-24., -52., u) + 1.1 * n
                - (v - m.stream(u) - 3.1 * ramp(-30., -50., u)).abs()
        }
        Lagoon => m.bowl + n - u.hypot(v),
        Mesa => 7.1 + 0.73 * n - sea,
    }
}
// Cut the tributary and bank its rim before creating the overhead shell.
// Keep graded docks and the old approach landings even when there is no
// lake. At the crossing the ramp replaces the streambed only at its edges.
fn fracture(m: Island, u: f32, v: f32, surface: f32) -> f32 {
    let d = v * loop_side(m);
    let a = v.abs();
    let sea = (v - m.stream(u)).abs();
    let chute = west(m, u, v);
    let flow = channel(m, u, v);
    let rib = (u * 0.65 + v * 0.37 + m.phase).cos() + 0.48 * (v * 0.59 - u * 1.09).sin();
    let boulder = 8.55 + rib * 0.98 + 0.86 * (u * 0.2).cos();
    let outer = ramp(2.1, 6.8, west_axis(m, v) - u);
    let skirt = ramp(-7.6, -2.4, chute) * ramp(26., 20., d) * ramp(-38., -30., d - 6.25 * outer);
    let wall = ramp(6.9, 11.2, sea)
        * ramp(17.6, 10.8, sea)
        * ramp(11., 17., -u)
        * ramp(m.rim + 1., m.rim - 7., -u)
        * (-u / 26.).clamp(0., 1.);
    let solid = match m.form() {
        super::atoll::Form::Mesa => 1.,
        super::atoll::Form::Lagoon => 0.82,
        super::atoll::Form::Narrows => 0.54,
        _ => 0.,
    };
    let mut y = lerp(surface, surface.max(boulder), skirt.max(wall * solid));
    let bedrock = -10.4 + 0.96 * (u * 0.38 + m.phase).cos() + 0.36 * rib;
    let basin = flow.max(5.9 - sea);
    let open = ramp(-1.9, 1.9, basin).max(flood_floor(m, u, v - m.stream(u))) * ramp(-73., -63., u);
    y = lerp(y, bedrock.min(y), open);
    // The centreline under the diver and the opposite tide shrine stay
    // navigable even on dry mesa islands, where the river flows below land.
    let dock = ramp(7.8, 2.9, u.abs()) * ramp(19., 11., a);
    y = lerp(y, surface.min(y), dock);
    let plunge = ramp(5.4, 2.4, u.abs()) * ramp(15.6, 10.4, v) * ramp(-15., -9., v);
    y = lerp(y, y.min(-7.65 + rib * 0.45), plunge);
    let arch = ramp(-1.5, 0.76, chute) * ramp(28.4, 25.2, d) * ramp(-42., -39., d);
    lerp(y, bed(m, u, v), arch)
}
pub(super) fn carve_for(m: Island, u: f32, v: f32, surface: f32, generator: u32) -> f32 {
    let old = carve(m, u, v, surface);
    if generator < 9 || v.abs() > 43. || u >= 15. {
        return old;
    }
    let new = fracture(m, u, v, surface);
    let shoulder = ramp(11.2, 15.8, v.abs()) * ramp(-28., -40., u);
    let paths = ramp(11.3, 20., v.abs()) * ramp(-22.6, -27., u);
    lerp(new, old, ramp(7.5, 15., u).max(shoulder).max(paths))
}

fn fault_roof(m: Island, u: f32, v: f32) -> f32 {
    use super::atoll::Form::*;
    let d = v * loop_side(m);
    let sea = (v - m.stream(u)).abs();
    let rugged = (u * 0.54 + v * 0.23 - m.phase).cos() + 0.47 * (v * 0.91 - u * 0.67).cos();
    // Taper the lintel as it meets the forest fork. The trail behind
    // the low side of the portal curves back towards the gallery and
    // needs clearance even under the outward displacement of its rim.
    let outer = ramp(2.1, 6.8, west_axis(m, v) - u);
    // In dense forest the old-growth bend can approach the outer wall.
    // Cut the lintel back around the actual bend, not the full gallery.
    let branch = if u < -22. && d < -22. {
        let bend = super::upland::anchor(m, 0);
        let tight = ramp(-28.5, -27.9, bend.x) * ramp(30., 28.9, bend.z.abs());
        tight * ramp(9., 3., (bend.x - u).hypot(bend.z - v))
    } else {
        0.
    };
    let mut cave = (west(m, u, v) + 2.49 - (1.13 + branch) * outer * ramp(-20., -27., d))
        .min(22.5 - d + rugged)
        .min(34.4 + d + 0.96 * rugged - 6.25 * outer);
    // Breached islands have no rock bridge over the shipping channel.
    // The chamber mouths face each other across the water instead.
    if matches!(m.form(), Sound | Narrows) {
        let breach = if m.form() == Sound { 6.2 } else { 3.95 };
        cave = cave.min(sea - breach + 0.95 * rugged);
    }
    let mouth = -m.rim + 1.24 * rugged + 1.85 * (v * 0.75 - m.phase).cos();
    let fracture = (10.8 + 1.1 * rugged - sea).min(u - mouth);

    let hood = match m.form() {
        Mesa => fracture
            .min(24. - u)
            .max(17.6 + 1.88 * rugged - (u * 0.6).hypot(v * 1.2)),
        Cape => (11.9 + 1.6 * rugged - (v - 1.5).abs())
            .min(u + 17.)
            .min(23. - u),
        Sound | Narrows => -100.,
        Lagoon => fracture.min(-u - 18.2 + 1.24 * rugged),
    };
    // Oculi and a rift above the submerged stair open sunlight onto the
    // fork, without opening an invisible collision ceiling.
    let window = (u - west_axis(m, v) + 0.25).hypot((d + 20.3) * 0.82) - 2.45 + 0.28 * rugged;
    let eye = (u + 29.3).hypot((d + 11.2) * 1.1) - 1.58 + 0.2 * rugged;
    let quay = (u * 0.81).hypot((v - 13.9) * 0.89) - 8.5 + 0.39 * rugged;
    let outer_sky = (u + 38.4).hypot((v - m.stream(u)) * 0.94) - 3.35 + 0.39 * rugged;
    let hood = if m.form() == Mesa {
        hood.min(outer_sky)
    } else {
        hood
    };
    let shrine = (u * 1.12).hypot((v + 15.) * 0.757) - 7.38 + 0.52 * rugged;
    hood.max(cave).min(window).min(eye).min(quay).min(shrine)
}
fn fault_ceiling(m: Island, u: f32, v: f32) -> f32 {
    let d = v * loop_side(m);
    let aperture = ramp(-2.8, 1., west(m, u, v));
    let flash = (0.54 * u + 0.45 * v - m.phase).sin() * 0.49 + (v * 1.2 - u * 1.1).cos() * 0.18;
    let axis = (v - m.stream(u)).abs();
    let trunk = 5.7 + 1.11 * (u * 0.22 + m.phase).sin() - ramp(3.8, 10.5, axis) * 4.35;
    let mut vault = 8.83 + ramp(8., 25., v.abs()) * 2.46;
    if m.cave != 0 {
        let peak = match plan(m) {
            1 => 4.8,
            2 => -1.75,
            3 => 1.36,
            4 => 3.69,
            _ => -2.24,
        };
        let bowl = ramp(13.3, 3.2, (d + 16.8).hypot((u - west_axis(m, v)) * 0.95));
        let curving = ramp(5., 11., d.abs()) * ramp(27., 20., d.abs());
        vault += peak * bowl + curving * ((v * 0.68 + m.phase).sin() * 0.87 + roll(m, 18) * 1.17);
    }
    let spring = ramp(12., 4., u.abs()) * ramp(0., -5., v);
    trunk + aperture * (vault - trunk) + 4.2 * spring + flash
}
// Sweeping sill carried over the underground river. Where a portal opens
// in the flood channel the cap descends to a low facet beneath the ridge.
pub(super) fn crown(m: Island, u: f32, v: f32, edge: f32, soffit: f32, weather: f32) -> f32 {
    use super::atoll::Form::*;
    let bench =
        9.3 + weather + 1.2 * (0.29 * u + 0.25 * v + m.phase).cos() - 1.56 * ramp(3.4, 0., edge);
    let rock = match m.form() {
        Mesa => {
            10.5 * ramp(32., 3., (u + 7.8).hypot((v + 1.5) * 1.43))
                + 5.2 * ramp(22., 3., (u + 42.2).hypot(v))
        }
        Sound => 2.6 * ramp(8., 20., v.abs()),
        Cape => 6.1 * ramp(28., 1., (u - 0.4).hypot(v * 1.35)),
        Narrows => 4.8 * ramp(12., 2., (u + 35.).hypot(v)),
        Lagoon => 1.1,
    };
    (bench + rock).max(soffit + 2.03 + 0.35 * weather)
}

// A crossing is a continuous, bidirectional walk/swim. The longer one
// starts outside the court, passes the submerged pillars, and returns to
// daylight beyond the older forest cave. No teleport or stance switch.
fn crossing_coordinates(m: Island, k: usize, t: f32) -> (f32, f32) {
    let d = loop_side(m);
    let (u, v) = if k == 0 {
        let v = lerp(28.5, -42., t) * d;
        (west_axis(m, v), v)
    } else if t < 0.25 {
        let v = 28.5 * d * (1. - t / 0.25);
        (west_axis(m, v), v)
    } else if t < 0.65 {
        let u = lerp(west_axis(m, 0.), axis(m, 0.), (t - 0.25) / 0.4);
        (
            u,
            m.stream(u) * ramp(-15., -10., u) * ramp(32., 19., u)
                + 2.81 * ramp(-14., -9., u) * ramp(21., 10., u),
        )
    } else {
        let v = -41. * d * (t - 0.65) / 0.35;
        (axis(m, v), v)
    };
    (u, v)
}
pub(super) fn crossing(m: Island, k: usize, t: f32) -> Vec3 {
    let (u, v) = crossing_coordinates(m, k, t);
    let p = m.point(u, v, 0.);
    p.with_y((terrain::floor(p.x, p.z) + walking::EYE).max(0.36))
}
pub(super) fn visit(mut c: super::Camera, m: Island, k: usize) -> super::Camera {
    let d = loop_side(m);
    let eye = if k == 0 {
        crossing(m, 0, (28.5 - 13.4) / 70.5)
    } else {
        crossing(m, 0, (28.5 + 14.8) / 70.5)
    };
    let v = if k == 0 { 0.1 } else { -22.8 * d };
    let q = m.point(west_axis(m, v), v, if k == 0 { 0.31 } else { 4.82 });
    c.look(eye, q);
    c.eye = eye;
    c.float = false;
    c.fov = 73.;
    c.motion = Default::default();
    c.motion.foot = true;
    c
}

pub(super) fn carve(m: Island, u: f32, v: f32, surface: f32) -> f32 {
    if u.abs() < 9. || v.abs() >= 43. {
        return surface;
    }
    if u < 0. {
        let a = (v - m.stream(u)).abs();
        let wetness = ramp(flooded_width(m, u) + 1.9, flooded_width(m, u) - 1.56, a)
            * ramp(-9., -17., u)
            * ramp(-72., -63., u);
        let floor = -11.4 + 0.68 * (u * 0.46 - m.phase).cos() + 0.24 * (v * 1.7).sin();
        return lerp(surface, surface.min(floor), wetness);
    }
    let a = v.abs();
    let sea = wet(m, u, v);
    let arch = dry(m, u, v);
    let height = (v * 0.61 + u * 0.38).cos() * (0.48 * u - 0.27 * v + m.phase).sin();
    let grit = (u * 1.92 + v * 1.18).sin() * (u * 0.66 - v * 1.31).cos();
    let depth = -8.9 + height * 0.38 + grit * 0.095;
    let mouth_weight = ramp(10., 17., u) * ramp(72., 62., u);
    let seal = ramp(17., 25., u) * ramp(m.rim + 1., m.rim - 8., u);
    // Grow the abutments first, then scour the river and the gallery.
    // The skirts of the separate overhead solid terminate in these banks.
    let mut walls = (ramp(-7.7, -2., sea) * seal).max(ramp(-7.7, -2., arch) * ramp(40., 34., a));
    if m.cave != 0 {
        // Do not bring up the riverbed where the inner ring reaches
        // the channel. At this end the sea carve is still blending in.
        walls *= ramp(11., 17., u).max(ramp(5., 10., a));
    }
    let rock = 11.7 + height * 1.51 + grit * 0.27 + (u * 0.28 - v * 0.13).cos();
    let bank = lerp(surface, surface.max(rock), walls);
    let basin = lerp(bank, bank.min(depth), ramp(-2., 1.1, sea) * mouth_weight);

    // A submerged landing at each stairless ramp rises without a ledge,
    // including where the floor meets the sunken transverse channel.
    let walkway = 2. + 2.4 * ramp(30., 39., a) + height * 0.067 + grit * 0.023;
    let low = lerp(depth, -1.86, ramp(4.45, 7., a));
    let y = lerp(low, walkway, ramp(7., 14., a));
    let dry_weight = ramp(-2.0, 0.56, arch) * ramp(43., 39., a);
    let result = lerp(basin, y, dry_weight);
    if m.cave != 0 {
        let bay = flood_floor(m, u, v - m.stream(u)) * ramp(11.6, 7.1, a);
        lerp(result, result.min(depth), bay * (1. - dry_weight))
    } else {
        result
    }
}

// Signed room for the roof shell. The two openings cut through both
// skins of the closed solid and are also used by the shelter transition.
pub(super) fn roof(m: Island, u: f32, v: f32) -> f32 {
    let a = v.abs();
    let shape = (u * 0.62 + v * 0.44 + m.phase).sin() * 0.68 + (v * 1.12 - u * 0.83).cos() * 0.34;
    let sea = (wet(m, u, v) + 3.25).min((u - 18.).min(m.rim + 1. - u) + shape);
    let inland = (dry(m, u, v) + 3.25).min(36.8 - a + shape);
    let joined = sea.max(inland);
    let x = 34.9 + 1.8 * m.phase.cos();
    let hole = ((u - x) * 0.81).hypot((v - m.stream(x)) * 1.14) - 3.25 + shape * 0.36;
    let eye = ((u - axis(m, v) + 1.4) * 0.89).hypot((v + 21. * loop_side(m)) * 1.25) - 2.32
        + shape * 0.23;
    let joined = if super::world::active().generator >= 9 {
        // Stagger the three main portals independently. Ends taper to
        // buttresses where eroded walls meet their sloping footings.
        let western = (v - m.stream(u)).abs();
        let side = (u - axis(m, v)).abs();
        let arch = (inland
            + ramp(24., 35., v.abs()) * (shape + 1.16 * m.phase.sin() - 0.10 * side * side))
            .max(
                sea + ramp(39., 51., u) * (shape + 1.4 * m.phase.cos() - 0.057 * western * western),
            );
        let shoulder =
            0.71 * (u * 0.44 + v * 0.62 + m.phase).cos() + 0.28 * (v * 0.91 - 0.13 * u).cos();
        arch + shoulder
    } else {
        joined
    };
    let mut old = joined.min(hole).min(eye);
    if m.cave != 0 && plan(m) != 3 {
        let (x, z) = transept(m);
        let skylight =
            ((u - x) * (1.1 + 0.32 * roll(m, 23))).hypot((v - z) * 0.82) - 2.41 - 0.59 * roll(m, 8);
        old = old.min(skylight + 0.26 * shape);
    }
    if super::world::active().generator >= 9 {
        old.max(fault_roof(m, u, v)).min(hole).min(eye)
    } else {
        old
    }
}

pub(super) fn ceiling(m: Island, u: f32, v: f32) -> f32 {
    let sea = wet(m, u, v);
    let arch = dry(m, u, v);
    let dome = ramp(11., 17., v.abs()) * ramp(33., 29., v.abs());
    let opening = ramp(1., -2., sea.max(arch));
    let ribs = 0.38 * (0.75 * v + 0.38 * u + m.phase).sin() + 0.22 * (u * 1.54 - 0.95 * v).cos();
    let low = 3.3 + 4.3 * ramp(-1., 6.3, sea);
    let vault =
        7.95 + 0.81 * ramp(31., 37., v.abs()) + 3.8 * dome - (1. - ramp(-0.6, 2.6, arch)) * 2.19;
    let mut old = lerp(low, low.max(vault), ramp(-2., 1., arch)) + ribs - opening * 5.9;
    if m.cave != 0 && u > 14. {
        let peak = match plan(m) {
            1 => -1.39,
            2 => 3.62,
            3 => 1.23,
            4 => -1.07,
            _ => 4.74,
        };
        let wall = (u - axis(m, v)).abs();
        let crown = ramp(13., 3.1, wall) * dome;
        let groin = (v * 0.69 + 1.92 * roll(m, 23)).cos() * ramp(4., 10., wall);
        old += crown * peak
            + (0.92 * groin + roll(m, 18) * 1.17) * ramp(-1., 3., arch) * ramp(39., 30., v.abs());
        if arch > 1. && v.abs() > 14. && v.abs() < 31. && wall < 6.1 {
            old = old.max(9.72 + 0.29 * ribs);
        }
    }
    if super::world::active().generator >= 9 && u < 22. {
        lerp(fault_ceiling(m, u, v), old, ramp(14., 22., u))
    } else {
        old
    }
}
pub(super) fn shelter(m: Island, u: f32, v: f32, y: f32) -> f32 {
    if super::world::active().generator >= 9 {
        return ramp(-1.25, 3., roof(m, u, v)) * ramp(1.1, -1.1, y - ceiling(m, u, v));
    }
    if u.abs() < 9. || v.abs() > 43. {
        return 0.;
    }
    if u < 0. {
        return ramp(-17., -23., u)
            * ramp(-m.rim, -m.rim + 5., u)
            * ramp(
                flooded_width(m, u) + 1.,
                flooded_width(m, u) - 2.,
                (v - m.stream(u)).abs(),
            )
            * ramp(0., -2.5, y);
    }
    ramp(-1.25, 3., roof(m, u, v)) * ramp(1.1, -1.1, y - ceiling(m, u, v))
}
pub(super) fn reserved(m: Island, u: f32, v: f32) -> bool {
    if super::world::active().generator >= 9
        && ((u < 0. && west(m, u, v) > -0.2) || (u.abs() < 35. && (v - m.stream(u)).abs() < 5.26))
    {
        return true;
    }
    if u.abs() < 10. || v.abs() > 46. {
        return false;
    }
    if u < 0. {
        return u > -69. && (v - m.stream(u)).abs() < 3.55;
    }
    (v - m.stream(u)).abs() < 4.0 && u < 69. || dry(m, u, v) > 0.48
}

// Continuous approach samples. Paths 0/1 start on dry ground outside
// either forest door. Path 2 turns around the rock pier and rejoins the pool.
pub(super) fn path(m: Island, k: usize, t: f32) -> Vec3 {
    let t = t.clamp(0., 1.);
    let (u, v) = if k == 2 {
        let v = loop_side(m) * (21. - 14. * ((t - 0.49) / 0.51).max(0.));
        let u = lerp(axis(m, v), return_axis(m, v), (t / 0.49).min(1.));
        (u, v)
    } else {
        let v = if k == 0 { 1. } else { -1. } * (41. - 34. * t);
        (axis(m, v), v)
    };
    let p = m.point(u, v, 0.);
    p.with_y((terrain::floor(p.x, p.z) + walking::EYE).max(0.36))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::atoll::islands;

    #[test]
    fn separate_cave_networks_share_their_doorways_and_keep_legacy_shores() {
        use crate::island::atoll::islands_for;
        let mut all = std::collections::HashSet::new();
        let mut maps = std::collections::HashSet::new();
        for seed in [405, 693417, 2036, 42, u64::MAX] {
            let old = islands_for(seed, 10);
            let new = islands_for(seed, 11);
            let mut plans = std::collections::HashSet::new();
            assert_eq!(new.len(), old.len());
            for m in new {
                let other = old[m.id];
                assert_eq!(other.cave, 0);
                assert_eq!(other.o, m.o);
                assert!(plans.insert(plan(m)));
                all.insert(plan(m));
                for gate in [-41., 41.] {
                    assert_eq!(axis(m, gate), axis(other, gate));
                    assert_eq!(west_axis(m, gate), west_axis(other, gate));
                }
                for west in [true, false] {
                    let (u, s) = reef(m, west);
                    assert!(side_bay(m, u, s) > 3.);
                    assert_eq!(side_bay(other, u, s), 0.);
                }
                // Sample the actual carve, not the labels. A passage must
                // join the main aisle without a raised seam in the sill.
                let (x, v) = transept(m);
                for i in 0..50 {
                    let u = lerp(axis(m, v), x, i as f32 / 49.);
                    let floor = carve(m, u, v, 15.);
                    assert!(dry(m, u, v) > 1.8 && (floor - 2.).abs() < 0.14);
                    if roof(m, u, v) > 0. {
                        assert!(ceiling(m, u, v) > floor + 3.4);
                    }
                }
                let mut signature = Vec::new();
                for row in 0..30 {
                    let v = -loop_side(m) * (10. + row as f32 * 0.7);
                    for col in 0..42 {
                        let u = 15. + col as f32;
                        signature.push(carve(m, u, v, 16.) < 3.);
                    }
                }
                assert!(maps.insert(signature));
            }
            assert_eq!(islands_for(seed, 10)[0].cave, 0);
            assert_eq!(islands_for(seed, 11)[0].cave, new[0].cave);
        }
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn drainage_forms_and_overland_crossings() {
        use crate::island::atoll::Form::*;
        let mut forms = std::collections::HashSet::new();
        for seed in (0..96).chain([405, 693417, 2036, u64::MAX]) {
            let pair = islands(seed);
            let unique: std::collections::HashSet<_> = pair.iter().map(|m| m.form()).collect();
            assert_eq!(unique.len(), pair.len());
            for m in pair {
                let grade = |u, v| carve_for(m, u, v, crate::island::upland::height(m, 9, u, v), 9);
                forms.insert(m.form());
                match m.form() {
                    Mesa | Cape => assert!(fault_roof(m, 0., 0.) > 2.),
                    Narrows | Sound => {
                        for i in 0..64 {
                            let u = -(i as f32);
                            assert!(fault_roof(m, u, m.stream(u)) < 0.);
                            assert!(grade(u, m.stream(u)) < -3.);
                        }
                    }
                    Lagoon => assert!(fault_roof(m, 0., 0.) < 0.),
                }
                // The shrine and diving well remain open on all island
                // layouts, including those with a fully roofed centre.
                assert!(fault_roof(m, 0., -10.4) < -1.);
                assert!(grade(0., -10.4) < -4.);
                assert!(grade(0., 9.) < -6.);
                for k in 0..2 {
                    let mut wet = false;
                    let mut high = false;
                    let mut dry_after = false;
                    for i in 0..=240 {
                        let (u, v) = crossing_coordinates(m, k, i as f32 / 240.);
                        let y = grade(u, v);
                        if i == 0 || i == 240 {
                            assert!(y > 2., "seed {seed} trail {k} has no landing {y}");
                        }
                        wet |= y < -4.;
                        high |= fault_roof(m, u, v) > 0.5;
                        dry_after |= wet && y > 1.;
                        if fault_roof(m, u, v) > 0. {
                            assert!(
                                fault_ceiling(m, u, v) - y.max(0.) > 2.9,
                                "low portal {seed} at {u}/{v} above {y}"
                            );
                        }
                    }
                    assert!(wet && high && dry_after);
                }
            }
        }
        assert_eq!(forms.len(), 5);
    }

    #[test]
    fn galleries_stay_open_and_connect_to_the_pool() {
        for seed in (0..32).chain([693417, 405, 2036, u64::MAX]) {
            for m in islands(seed) {
                for sign in [-1., 1.] {
                    for i in 0..=136 {
                        let v = sign * (7. + 0.25 * i as f32);
                        let u = axis(m, v);
                        let y = carve(m, u, v, 4.4);
                        if i == 0 {
                            assert!(y < -1.4);
                        }
                        if v.abs() >= 14. {
                            assert!(y >= 1.90);
                        }
                        assert!(ceiling(m, u, v) > y + 3.);
                    }
                    for i in 17..=60 {
                        let u = sign * i as f32;
                        assert!(carve(m, u, m.stream(u), 4.4) < -7.5);
                    }
                    let v = sign * 26.4;
                    assert!(roof(m, axis(m, v), v) > 2.);
                }
                for i in 0..=56 {
                    let v = loop_side(m) * (7. + 0.25 * i as f32);
                    let u = return_axis(m, v);
                    assert!(roof(m, u, v) > 1.);
                    let y = carve(m, u, v, 13.);
                    assert!(ceiling(m, u, v) > y + 3.);
                    if i == 0 {
                        assert!(y < -1.4);
                    }
                }
                let x = 34.9 + 1.8 * m.phase.cos();
                let v = -21. * loop_side(m);
                assert!(roof(m, x, m.stream(x)) < -2.);
                assert!(roof(m, axis(m, v) - 1.4, v) < -1.8);
            }
        }
    }
}
