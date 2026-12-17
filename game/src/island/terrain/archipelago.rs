//! Geography for worlds saved with generator three. Coordinates are in metres.
//! The relief profile and regional fault system are chosen once per seed.
//! Near field, chart, navigation and long-range terrain use identical samples.
use super::*;

#[derive(Clone, Copy)]
struct Isle {
    x: f32,
    z: f32,
    dx: f32,
    dz: f32,
    width: f32,
    depth: f32,
    height: f32,
    bend: f32,
}
#[derive(Clone, Copy)]
pub(super) struct Region {
    isles: [Isle; 8],
    summit: f32,
    gap: f32,
    axis: f32,
    lip: f32,
    cut: f32,
    offset: f32,
    shape: u64,
    tilt: f32,
}
pub(in crate::island) fn coast_type(seed: u64) -> &'static str {
    [
        "Broken caldera",
        "Twin fault blocks",
        "Crescent bank",
        "Fjord channels",
        "Volcanic massif",
        "Outer cays",
    ][(key(seed, 0x4348_4149_4e00_0001, 0, 0, 0) % 6) as usize]
}
impl Region {
    pub(super) fn new(seed: u64, relief: u32) -> Self {
        let mut r = Rng::new(key(seed, 0x435241544552, 0, 0, 0));
        let phase = r.range(-0.27, 0.27);
        let shape = key(seed, 0x4348_4149_4e00_0001, 0, 0, 0) % 6;
        let tilt = if r.chance(0.5) { -1. } else { 1. };
        let strength = 0.54 + 0.48 * relief.min(2) as f32;
        let isles = std::array::from_fn(|k| {
            let mut g = Rng::new(key(seed, 0x415243534544, 0, 0, k as u64));
            let i = k as f32;
            let a = i / 7.;
            // Collapse determines which parts of a plate survive. Different
            // histories give the coastline large-scale asymmetry.
            let (x, z, heading, span, depth, rise, bend) = match shape {
                // Broken caldera rim, open to the south.
                0 => {
                    let az = -0.55 + 4.25 * a + phase + g.sym() * 0.19;
                    let dist = g.range(105., 166.);
                    (
                        dist * az.cos(),
                        -dist * az.sin(),
                        az + g.sym() * 0.85,
                        g.range(15., 42.),
                        g.range(8., 22.),
                        if k % 3 == 0 || g.chance(0.62) {
                            g.range(9., 33.)
                        } else {
                            -7.
                        },
                        g.sym() * 0.54,
                    )
                }
                // Two clusters atop narrow fault-bounded blocks.
                1 => {
                    let sign = if k < 4 { 1. } else { -1. };
                    let dz = (i % 4. - 1.5) * 27.;
                    let heading = phase * 1.6 + 0.41;
                    (
                        (134. + g.sym() * 25.) * sign + dz * heading,
                        sign * 60. + dz,
                        heading + g.sym() * 0.25,
                        g.range(9., 23.),
                        g.range(5., 17.),
                        g.range(14., 39.),
                        g.sym() * 0.55,
                    )
                }
                // Crescent shoal and sand cays along one side of a bank.
                2 => {
                    let az = 0.41 + 2.8 * a + phase;
                    let dist = g.range(109., 145.);
                    (
                        tilt * dist * az.cos(),
                        -dist * az.sin(),
                        az * tilt + g.sym() * 0.32,
                        g.range(27., 47.),
                        g.range(7., 16.),
                        if k == 3 || k == 6 {
                            -7.
                        } else {
                            g.range(4., 17.)
                        },
                        -tilt * g.range(0.1, 0.46),
                    )
                }
                // Parallel ridges shedding long gravel spits into fjords.
                3 => {
                    let x = -167. + 47. * i + g.sym() * 8.;
                    let z = if x.abs() < 99. {
                        -142. + g.sym() * 18.
                    } else {
                        g.range(-104., -17.)
                    };
                    (
                        x,
                        z,
                        tilt * 0.41 + phase + g.sym() * 0.16,
                        g.range(35., 59.),
                        g.range(7., 16.),
                        g.range(15., 37.),
                        g.sym() * 0.32,
                    )
                }
                // A volcanic massif with satellite cones and a breached vent.
                4 => {
                    let az = TAU * a + phase;
                    let dist = if k == 7 { 0. } else { g.range(32., 54.) };
                    (
                        tilt * (82. + az.cos() * dist),
                        -117. + az.sin() * dist,
                        az + phase,
                        g.range(19., 36.),
                        g.range(17., 32.),
                        if k == 7 { 47. } else { g.range(5., 35.) },
                        g.sym() * 0.47,
                    )
                }
                // A string of eroded cays on a largely submerged reef.
                _ => {
                    let dist = g.range(128., 169.);
                    let az = 0.13 + 3.15 * a + phase;
                    (
                        dist * az.cos(),
                        -dist * az.sin(),
                        az + g.sym() * 0.62,
                        g.range(11., 37.),
                        g.range(4., 10.),
                        if k == 1 || k == 6 || g.chance(0.2) {
                            g.range(3., 11.)
                        } else {
                            -g.range(3., 9.)
                        },
                        g.sym() * 0.47,
                    )
                }
            };
            let (sn, cs) = heading.sin_cos();
            Isle {
                x,
                z,
                dx: sn,
                dz: cs,
                width: span,
                depth,
                height: rise * strength,
                bend,
            }
        });
        Self {
            isles,
            summit: r.range(20., 36.)
                * strength
                * [1.02, 1.32, 0.58, 1.11, 1.37, 0.52][shape as usize],
            gap: r.range(9., 25.),
            axis: r.range(-0.85, 0.85),
            lip: r.range(79., 116.),
            cut: r.range(6., 22.),
            offset: r.range(-25., 25.),
            shape,
            tilt,
        }
    }
}
impl Geology {
    pub(super) fn fault_line(&self, x: f32) -> f32 {
        self.region.lip
            + 25.
            + x * self.region.axis * 0.32
            + 10. * (x * 0.044 + self.region.axis).sin()
    }
    pub(super) fn archipelago(&self, x: f32, z: f32) -> f32 {
        let region = &self.region;
        let s = self.salt;
        let g = noise(x, z, 1.24, s ^ 11);
        let r = noise(x, z, 4.81, s ^ 2);
        let a = strata(x, z, 24., s ^ 21);
        let b = strata(x, z, 31., s ^ 78);
        let c = strata(x, z, 87., s ^ 825);
        let thicket = 1.92 * a + 0.66 * r + 0.2 * g;
        let xx = x + 7.7 * a + 1.35 * r;
        let zz = z + 8.9 * b + 0.88 * g;
        let radius = xx.hypot(zz);
        let mode = self.relief.min(2) as f32;
        // A shallow continental shelf broken into steps by the regional fault.
        let edge = x.abs().max(z.abs());
        let continental = match region.shape {
            1 => {
                ramp(74., 161., radius) * 46.
                    + ramp(46., 118., -zz) * ramp(95., 16., xx.abs()) * 60.
            }
            2 => ramp(31., 117., -zz) * (-20.),
            3 => ramp(35., 104., -zz) * 12.,
            4 => ramp(0., 124., -xx * region.tilt) * 56.,
            5 => ramp(34., 124., radius) * 41.,
            _ => 0.,
        };
        let apron = radius + 35. * c + region.axis * x * 0.25 + continental;
        let shoulder = ramp(66., 117., apron);
        let outer = ramp(134., 216., apron);
        let ripples = ((xx * region.axis + zz) * 0.31 + 6. * a + 4. * c).sin();
        let mut bed = -10.1 + 0.82 * thicket + 0.6 * b + (2.4 * c - 9.) * shoulder - 71. * outer
            + (1.6 * ripples + 5.6 * b + 8.1 * c) * (0.2 + 0.8 * shoulder);
        // The drowned rim periodically breaks into gaps around the bay.
        let rim = region.lip + (x * 0.041 + region.axis).sin() * 9.5 + 5. * b;
        let d = (xx * 0.76).hypot(zz) - rim;
        let skirt = ramp(20., 2., d.abs()) * ramp(38., 73., z);
        let eroded = ramp(-0.34, 0.19, a + 0.4 * b + 0.14 * r + 0.13 * region.axis);
        bed = lerp(
            bed,
            bed.max(-3.4 + 1.45 * thicket - 0.15 * d.abs()),
            skirt * eroded,
        );
        // Raised ribs run out from the islands and split the upper shelf.
        let rib = 1.
            - ((xx + region.axis * zz) * 0.095 + 2.4 * c + 0.83 * b)
                .sin()
                .abs();
        bed += rib.powi(3) * (4.2 + 5.3 * b) * shoulder;
        // A fault traverses Pacific water and forks toward the shelf.
        // Narrow terraces eroded in the walls describe the route to depth.
        let line =
            region.lip + 25. + xx * region.axis * 0.32 + 10. * (xx * 0.044 + region.axis).sin();
        let ravine = (zz - line).abs();
        let stem = xx - region.tilt * (25. + (zz - 49.) * 0.65);
        let split = region.cut + (zz - line) * 0.44;
        let branches = (stem.abs() - split).abs();
        let east = xx - 82. - (zz - 64.) * 0.59 - region.axis * 9.;
        let path = branches.min(east.abs());
        let cut = ramp(10., 1., path) * ramp(58., 86., z) * ramp(line + 23., line - 4., z);
        let trunk = ramp(20. + region.gap * 0.27, 3., ravine);
        let glen = (0.86 * trunk).max(0.56 * cut) * ramp(53., 84., z);
        bed -= glen * (46. + 12. * b + 3. * thicket) + 17. * trunk.powi(4) * ramp(59., 78., z);
        bed += 2.1 * (bed * 0.52 + 0.89 * r).sin() * ramp(0., 0.17, glen);
        let mut h = bed;
        if x.abs() < 85. && z.abs() < 78. {
            // Windward faces break sharply. The leeward hollow forms a
            // second crescent, a split inlet or a bank of limestone towers.
            let x0 = region.tilt * xx;
            let z0 = zz;
            let q = x0 + region.axis * z0 * 0.37;
            let coast = match region.shape {
                0 => 35. - (q * 0.86).hypot(z0 * 1.09) - 19. * bump(q, z0 - 27., region.gap, 15.),
                1 => {
                    (23. - (q + 11.).hypot(z0 * 0.69)).max(15. - (q - 21.).hypot((z0 - 3.) * 0.61))
                }
                2 => {
                    34. - (q * 0.79).hypot(z0 * 1.23)
                        - 26. * bump(q - 6., z0 + 23., region.gap, 18.)
                }
                3 => 30. - (q * 0.81).hypot(z0 * 0.88) - 27. * bump(q + 5., z0 + 1., 16., 17.),
                4 => (13. - (z0 - 7. - (q * 0.083).sin() * 9.).hypot(q * 0.29))
                    .max(27. - (q - 5.).hypot(z0 * 1.1)),
                _ => (29. - (q + 8.).hypot(z0 * 0.82)).max(10. - (q - 25.).hypot(z0 * 0.47)),
            };
            let spit = 5.9 - (x0 - 27. + 0.43 * z0).hypot((z0 - 14.) * 0.24);
            let base = (coast + 1.96 * thicket + 1.6 * (mode - 1.))
                .max(spit + 0.8 * thicket)
                .max(8.5 - x.hypot(z));
            let inlet = base
                .min(39. - z + r)
                .min(45. - x + r)
                .min(z + 54. + b)
                .min(x + 65.);
            let beach = ramp(3., 22., z) * ramp(31., 14., x.abs());
            let inclination = lerp(0.89, 0.30, beach);
            let lip = ramp(-2., 3.4, inlet) * (1. - beach) * (3.8 + 2.1 * mode + 1.34 * thicket);
            let mount = bump(
                q - region.offset * 0.61,
                z0 + 6.,
                11. + region.gap * 0.31,
                16.,
            );
            let dome = bump(q + 16., z0 + 6., 8., 12.);
            let crags = (0.5 + 0.5 * (0.46 * x0 + 0.14 * z + thicket).sin()).powi(3);
            let rise = 0.18 * inlet.max(0.)
                + ramp(0.4, 11., inlet)
                    * (region.summit * (mount + 0.47 * dome)
                        + 3.4 * thicket
                        + crags * (3. + 3. * mode));
            let shore = inlet.min(0.) * inclination + lip + rise.max(0.);
            // Detached rock needles and spurs in the bay.
            let mut high = shore;
            for m in &self.stacks {
                let dist = ((xx - m.x) / m.rx).hypot((zz - m.z) / m.rz);
                let pillar =
                    m.h * (0.76 + mode * 0.33) + 5. * mode - 2.9 - (dist * 1.28).powi(3) * 8.5
                        + thicket * 1.77;
                high = high.max(pillar);
            }
            let coast = high
                .min(1.8 * (46. - x + 4. * b))
                .min(0.79 * (38.5 - z + 5. * a + 0.81 * r))
                .min(1.5 * (z + 53. + 4. * b))
                .min(1.5 * (64. + x + 3. * a));
            h = lerp(h, coast, ramp(-11., -4., coast));
        }
        // Islands vary from low bent spits to steep tilted granitic crags.
        for isle in &region.isles {
            let dx = xx - isle.x;
            let dz = zz - isle.z;
            if dx.abs().max(dz.abs()) > 131. {
                continue;
            }
            let u = (dx * isle.dx + dz * isle.dz) / isle.width;
            let v = (dz * isle.dx - dx * isle.dz) / isle.depth + isle.bend * u * u;
            let d = u * u + v * v;
            if d > 3.61 {
                continue;
            }
            let cliff = ramp(-0.3, 0.64, isle.bend * 1.6 + v + 0.37 * a);
            let shore = (1. - d.sqrt()) * isle.depth;
            let shelf = ramp(3.61, 1.35, d);
            let ridge = (0.72 + 0.24 * (u * 10. + b * 2.).sin() + 0.14 * a).max(0.18);
            let crest = ramp(-1., isle.depth * 0.75, shore) * ridge;
            let rise = if isle.height > 0. {
                isle.height * crest
                    + shore.min(0.) * (0.31 + cliff * 1.4)
                    + cliff * ramp(-1.3, 2.2, shore) * (4. + mode * 2.)
            } else {
                isle.height - 0.66 * shore.abs()
            };
            let y = rise + thicket * (0.82 + 0.84 * cliff);
            h = lerp(
                h,
                h.max(y),
                shelf * ramp(161., 125., z) * ramp(224., 186., edge),
            );
        }
        // Navigable channels surround a fixed collection of landmarks.
        // Height restrictions taper in before entering their protected water.
        // Meander the fairways but always retain a clear navigable core.
        let west = ramp(15., 5., (x + 76. + 2.9 * a).hypot(z - z.clamp(-65., 54.)));
        let east = ramp(16., 6., (x - 72. + 2.9 * b).hypot(z - z.clamp(-65., 54.)));
        let north = ramp(16., 6., (z + 64.5 + 2.9 * b).hypot(x - x.clamp(-76., 72.)));
        let south = ramp(16., 6., (z - 52.5 + 2.5 * b).hypot(x - x.clamp(-76., 91.)));
        let arch = ramp(8., 3., (x - 52.).abs()) * ramp(48., 35., (z - 6.).abs());
        let kelp = ramp(12., 4., (x + 54.).abs()) * ramp(18., 9., (z - 40.).abs());
        let gates = ramp(10., 4., (x.abs() - (z - 54.)).abs()) * ramp(96., 86., z);
        let lane = west
            .max(east)
            .max(north)
            .max(south)
            .max(arch)
            .max(kelp)
            .max(gates);
        let channel = -6.7 + 0.63 * thicket + 0.79 * b;
        h = lerp(h, h.min(channel), lane);
        // Stable cave abutments either side of the roof and the arch.
        let under = ramp(
            25.,
            14.,
            (x - x.clamp(43., 66.)).hypot((z - 51.) * 0.95 + 1.7 * b),
        );
        h = lerp(h, -9.2 + 0.54 * thicket, under);
        let buttress = ramp(16., 8., (x - 52.).abs()) * ramp(16., 8., (z - 8.).abs());
        h = lerp(h, -10.4 + 0.86 * thicket, buttress);
        // The sinkhole joins the trench by a branching channel at the
        // outer wall. Its outlet can wind either way along the fault.
        if x > 70. && z > 13. {
            let join = ramp(70., 89., x) * ramp(13., 39., z);
            let yaw = region.tilt * (0.58 + 0.33 * region.axis);
            let xx = xx - (88. + (zz - 54.) * yaw);
            let d = (xx.abs() - ramp(62., line.max(72.), zz) * (9. + region.cut))
                .hypot((zz - zz.clamp(54., line.max(56.))) * 0.69);
            let depth = -45. + 5.8 * b - 19. * ramp(55., 116., z);
            h = lerp(h, h.min(depth), ramp(22., 4., d) * join);
        }
        // A deep marginal basin replaces the exposed ends of the mesh.
        let sink = ramp(115., 205., z).max(ramp(189., 256., edge));
        h = lerp(h, -117. + 8. * c + 1.5 * thicket, sink);
        let depth = -122.
            + 10.
                * ramp(
                    0.94,
                    0.41,
                    bump(x - 215. + 6. * b, z - 217. + 7. * a, 52., 48.),
                );
        h = lerp(
            h,
            h.min(depth),
            ramp(0.12, 0.78, bump(x - 215., z - 217., 64., 63.)),
        );
        if h > 45. {
            45. + 21. * ((h - 45.) / 21.).tanh()
        } else {
            h.max(-122.)
        }
    }
}

impl Field {
    // Wind-cut stacks rise in clusters, matching the broken tops of the
    // coastal spurs. The undercut and balcony geometry participates in
    // collision and inside-solid checks like every other closed volume.

    // Where a ridge falls into the sea, joint planes carry through the
    // whole headland. Wave action opens notches at the high water line and
    // breaks individual beds off into an apron of tumbled slabs.
    fn ridge_beds(&mut self, m: atoll::Island) {
        let flank = upland::anchor(m, 2).z.signum();
        let salt = self.geo.salt ^ (m.id as u32).wrapping_mul(0x73cd7ac9);
        let mut sequence = Rng::new(key(m.seed, 0x535452494b45, m.id as i32, 0, 0));
        let vein = sequence.range(-0.18, 0.19);
        let interval = sequence.range(1.44, 3.74);
        let load = sequence.range(0.07, 0.35);
        let slab = sequence.range(0.4, 1.0);
        let dark = vec3(0.24, 0.27, 0.31);
        let pale = vec3(0.68, 0.58, 0.425);
        let pigment = dark.lerp(pale, sequence.range(0.26, 0.91));
        let trails = [upland::trail(m, 6), upland::trail(m, 7)];
        let mut chain: Vec<Vec3> = Vec::new();
        let mut angle = 0.207f32;
        let mut group = 0;
        while angle < 0.912 {
            let mut rng = Rng::new(key(m.seed, 0x4c414d494e41, group, m.id as i32, 0));
            let outward = -m.a * angle.cos() + m.b * (flank * angle.sin());
            let along = Vec3::Y.cross(outward);
            angle += rng.range(0.031, 0.072);
            group += 1;
            let mut d = m.extent() - 4.;
            let sample = |f: &Self, p: Vec3| f.sample(p.x, p.z, f.ground_end);
            while d > 63.2 && sample(self, m.o + outward * d) < 0.45 {
                d -= 0.44;
            }
            let base = m.o + outward * d;
            let uphill = sample(self, base - outward * 3.7);
            if d < 63.3 || uphill < 3.5 || chain.iter().any(|&p| p.distance_squared(base) < 8.) {
                continue;
            }
            chain.push(base);
            let angle_offset = rng.range(-0.48, 0.48);
            let face = outward * angle_offset.cos() + along * angle_offset.sin();
            let side = Vec3::Y.cross(face);
            let crest = uphill * rng.range(0.7, 1.10);
            let length = rng.range(2.58, 4.24);
            let width = rng.range(1.47, 2.81);
            let dip = rng.range(-0.34, 0.34);
            let beds = 3 + rng.below(5);
            for i in 0..beds {
                // Alternating blocks recede down the face. The tail of
                // each group broadens where the talus reaches the shallows.
                let w = match i {
                    0 => 1.,
                    1 | 2 => rng.range(0.45, 0.78),
                    _ => rng.range(0.23, 0.58),
                };
                let drift = if i == 0 {
                    0.
                } else {
                    rng.range(0.45, 1.18) * if i % 2 == 0 { -1. } else { 1. }
                };
                let advance = if i == 0 {
                    0.31
                } else {
                    rng.range(0.2, 1.65) + (1. - w) * 4.7
                };
                let q = base + side * length * drift + face * advance;
                let floor = sample(self, q);
                if !(-29.0..3.9).contains(&floor) {
                    continue;
                }
                let radius = width * w;
                let span = length * w * if i > 0 { rng.range(0.75, 1.16) } else { 1. };
                // Never reach across the mouth of a channel or push a
                // balcony into a switchback when the ridge is very narrow.
                let (uq, vq) = m.local(q);
                let center = vec3(uq, 0., vq);
                let clearance = (6.0 + 0.43 * span).max(1.35 * span + 2.35);
                if trails.iter().any(|trail| {
                    trail.windows(2).any(|pair| {
                        let delta = (pair[1] - pair[0]).with_y(0.);
                        let offset = (center - pair[0]).with_y(0.);
                        let t =
                            (offset.dot(delta) / delta.length_squared().max(1.0e-5)).clamp(0., 1.);
                        (offset - t * delta).length_squared() < clearance * clearance
                    })
                }) {
                    continue;
                }
                let mut safe = true;
                for j in 0..=12 {
                    let a = TAU * j as f32 / 12.;
                    let point = if j == 12 {
                        q
                    } else {
                        q + 1.38 * (face * radius * a.cos() + side * span * a.sin())
                    };
                    let (u, v) = m.local(point);
                    if (v - m.stream(u)).abs() < 8.1
                        || upland::reserve(m, u, v)
                        || m.margin(u, v) < 5.9
                    {
                        safe = false;
                        break;
                    }
                }
                if !safe {
                    continue;
                }
                let toe = floor - radius - 1.65;
                let summit = (crest * w * if i == 0 { 1. } else { rng.range(0.24, 1.08) })
                    .max(floor + radius * 0.8);
                let offset = rng.sym() * 0.27;
                let cant = side * rng.sym() * 0.47 - face * load * radius;
                let notch = rng.range(0.07, 0.31);
                // Include the superelliptic corners, erosion and overhang
                // before committing an exposed bed to the walking mesh.
                let reach = 1.89 * span.max(radius) + cant.length() + 0.57;
                if self.overlaps_town(q, Vec3::splat(reach))
                    || self.necropolis.iter().any(|s| s.guard_radius(q, reach)) {
                    continue;
                }
                let start = self.v.len() as u32;
                let rows = ((summit - toe) * 3.1).clamp(12., 69.) as u32;
                let cols = if i == 0 { 28 } else { 16 };
                // Superellipse cross sections produce broad fractured faces.
                // Rotate the bedding relative to each exposed block.
                for row in 0..=rows {
                    let t = row as f32 / rows as f32;
                    let h = lerp(toe, summit, t);
                    let z = h + (q - m.o).dot(m.b) * vein;
                    let lamina = (z / interval + offset + 0.09 * (z * 0.67).cos()).rem_euclid(1.);
                    let crack = ramp(0.22, 0., (lamina - 0.28).abs());
                    let hard = ramp(0.31, 0.49, lamina) * ramp(1., 0.74, lamina);
                    let exposure = ramp(1.2, 0., (h - 0.28).abs());
                    let weathering = 1.11 - 0.22 * t - 0.18 * crack + 0.049 * hard
                        - notch * exposure
                        - 0.25 * ramp(0.88, 1., t);
                    for j in 0..cols {
                        let theta = TAU * (j as f32 / cols as f32);
                        let (s, c) = theta.sin_cos();
                        let oct = 1. / (c.powi(6) + s.powi(6)).powf(1. / 6.);
                        let lip = noise(q.x + c * 1.2 + 0.16 * z, q.z + s * 1.23, 0.83, salt);
                        let grain =
                            noise(q.x + 0.28 * z + 1.42 * c, q.z + 1.52 * s, 1.52, salt ^ 37);
                        let split =
                            ramp(-0.36, 0.08, c) * ramp(0.24, 0., (s + 0.33 + 0.14 * grain).abs());
                        let r = (weathering + 0.114 * lip + 0.08 * grain - 0.17 * split)
                            * lerp(1., oct, slab);
                        let dr = (face * radius * c + side * span * s) * r;
                        let grade =
                            vein * dr.dot(m.b) + dip * dr.dot(side) + 0.24 * grain + 0.21 * lip;
                        let p = q + cant * t + dr + Vec3::Y * (h + grade);
                        let wet = ramp(1.5, -0.6, p.y + lip * 0.37);
                        let cap = ramp(0.72, 1., t) * ramp(0.69, 2.5, p.y);
                        let patina = ramp(0.19, 0.74, lip * 0.3 + grain * 0.51 + cap);
                        let color = pigment
                            .lerp(stone(p), 0.37)
                            .lerp(vec3(0.23, 0.30, 0.12), patina * 0.89)
                            .lerp(vec3(0.17, 0.20, 0.216), wet * 0.83);
                        let ao = (0.76 + 0.19 * t - 0.28 * crack - 0.25 * split - 0.14 * exposure)
                            .clamp(0.28, 1.);
                        self.push(
                            p,
                            color * (0.96 + 0.19 * hard + 0.13 * lip + 0.08 * grain),
                            BASALT,
                            ao,
                        );
                    }
                }
                for r in 0..rows {
                    for j in 0..cols {
                        let a = start + r * cols + j;
                        let b = start + r * cols + (j + 1) % cols;
                        self.quad(a, b, b + cols, a + cols);
                    }
                }
                let cap = start + rows * cols;
                // A central, sloping cap keeps the crown closed even if
                // a joint splits the outer edge of the polygon.
                let upper = self.v.len() as u32;
                self.push(
                    q + cant + Vec3::Y * (summit + 0.20),
                    pigment.lerp(vec3(0.23, 0.30, 0.11), 0.73),
                    BASALT,
                    0.96,
                );
                self.push(q + Vec3::Y * toe, pigment, BASALT, 0.43);
                for j in 0..cols {
                    let k = (j + 1) % cols;
                    self.face(upper, cap + j, cap + k);
                    self.face(upper + 1, start + k, start + j);
                }
                self.finish(start);
            }
        }
    }

    // Basalt buttresses only grow on the exposed side of the high ridge.
    // Trace back from the tide line towards the summit. Each group uses one
    // set of inclined strata, with the tallest block welded into the wall.
    fn headlands(&mut self, m: super::super::atoll::Island) {
        let alpine = super::super::upland::anchor(m, 2).z.signum();
        let sample = |f: &Self, q: Vec3| f.sample(q.x, q.z, f.ground_end);
        for group in 0..16 {
            let mut rng = Rng::new(key(m.seed, 0x434c49464653, group, m.id as i32, 0));
            let angle = 0.213 + 0.043 * group as f32 + rng.sym() * 0.012;
            let outward = -m.a * angle.cos() + m.b * (angle.sin() * alpine);
            let across = Vec3::Y.cross(outward);
            let mut reach = 77.;
            while reach > 64. && sample(self, m.o + outward * reach) < 0.10 {
                reach -= 0.42
            }
            let crest = sample(self, m.o + outward * (reach - 3.1));
            if crest < 4.4 || reach < 64.3 {
                continue;
            }
            let phase = rng.f32() * TAU;
            let dip = rng.range(-0.23, 0.24);
            let height = crest * rng.range(0.36, 0.92);
            let density = 2 + rng.below(4);
            for tier in 0..density {
                let shaft = tier == 0;
                let step = if shaft { 0.28 } else { rng.range(0.9, 4.3) };
                let shift = if shaft { 0. } else { rng.range(-2.5, 2.5) };
                let q = m.o + outward * (reach + step) + across * shift;
                let floor = sample(self, q);
                if floor < -24. || floor > 4.4 {
                    continue;
                }
                let w = if shaft {
                    rng.range(1.54, 2.49)
                } else {
                    rng.range(0.61, 1.36)
                };
                let h = if shaft {
                    height
                } else {
                    height * rng.range(0.13, 0.61)
                };
                let y0 = floor - 2.8 - w;
                let tall = h - y0;
                let aspect = rng.range(0.73, 1.31);
                let tilt = outward * (0.24 - step * 0.17) + across * rng.sym() * 0.41;
                let shade = rng.range(0.82, 1.18);
                let start = self.v.len() as u32;
                let (rows, cols) = if shaft { (37, 26) } else { (20, 18) };
                let bite = rng.range(0.12, 0.24);
                let reach = 1.97 * w * aspect.max(1.) + tilt.length() + 0.52;
                if self.overlaps_town(q, Vec3::splat(reach))
                    || self.necropolis.iter().any(|s| s.guard_radius(q, reach)) {
                    continue;
                }
                for i in 0..=rows {
                    let t = i as f32 / rows as f32;
                    let y = y0 + t * tall;
                    let radius = (1.18 - 0.29 * t)
                        * (1. - 0.46 * ramp(0.87, 1., t))
                        * (1. - bite * ramp(1.37, 0., y.abs()));
                    for j in 0..cols {
                        let theta = TAU * j as f32 / cols as f32;
                        let (s, c) = theta.sin_cos();
                        let level = y + (shift + w * s) * dip;
                        let line = (level * 2.27 + phase).sin();
                        let strata = 0.125 * line + 0.064 * (level * 3.9 - phase).cos();
                        let flake = noise(c + q.x, level * 0.42 - s + q.z, 1.03, self.geo.salt);
                        let oct = 1. / (c.powi(6) + s.powi(6)).powf(1. / 6.);
                        let radial =
                            (radius + strata + 0.072 * flake + 0.062 * (5. * theta + phase).cos())
                                .max(0.14)
                                * oct
                                * w;
                        let dr = (outward * c + across * s * aspect) * radial;
                        let p = q
                            + dr
                            + tilt * t
                            + Vec3::Y * (y + dip * (shift + dr.dot(across)) + 0.19 * flake);
                        let salt = ramp(3., -0.8, p.y);
                        let green =
                            ramp(0.14, 0.8, flake + 0.12 * line + 0.32 * t) * ramp(0.5, 4., p.y);
                        let rock = stone(p)
                            .lerp(vec3(0.62, 0.48, 0.33), 0.24)
                            .lerp(vec3(0.175, 0.285, 0.092), green * 0.83)
                            .lerp(vec3(0.21, 0.22, 0.24), salt * 0.47);
                        self.push(
                            p,
                            rock * (shade * (1. + 0.13 * line + 0.18 * flake)),
                            BASALT,
                            (0.6 + 0.33 * t + 0.08 * line).min(1.),
                        );
                    }
                }
                for i in 0..rows {
                    for j in 0..cols {
                        let a = start + i * cols + j;
                        let b = start + i * cols + (j + 1) % cols;
                        self.quad(a, b, b + cols, a + cols);
                    }
                }
                let cap = start + rows * cols;
                for j in 1..cols - 1 {
                    self.face(start, start + j + 1, start + j);
                    self.face(cap, cap + j, cap + j + 1);
                }
                self.finish(start);
            }
        }
    }

    pub(super) fn stacks(&mut self) {
        if self.geo.generator >= 9 {
            for m in atoll::islands_for(self.geo.seed, self.geo.generator) {
                if m.modern {
                    self.ridge_beds(m);
                } else {
                    self.headlands(m);
                }
            }
        }
        let region = self.geo.region;
        for (k, isle) in region.isles.iter().copied().enumerate() {
            if isle.height < 0. {
                continue;
            }
            for side in [-1., 1.] {
                let mut rng =
                    Rng::new(key(self.geo.seed, 0x4e4545444c45, k as i32, side as i32, 0));
                let foot = vec3(
                    isle.x + isle.width * isle.dx * side,
                    0.,
                    isle.z + isle.width * isle.dz * side,
                );
                for j in 0..6 {
                    let x = foot.x + rng.sym() * 11.;
                    let z = foot.z + rng.sym() * 11.;
                    if x.abs() < 102. && z.abs() < 87. || z > 147. || x.abs().max(z.abs()) > 193. {
                        continue;
                    }
                    if self.geo.generator >= 6
                        && super::super::atoll::near(self.geo.seed, x, z).is_some()
                    {
                        continue;
                    }
                    let y = self.sample(x, z, self.ground_end);
                    if !(-20.0..6.0).contains(&y) {
                        continue;
                    }
                    let width = rng.range(1.65, 4.25);
                    let ht = rng.range(1.9, 4.9) * width + 0.33 * isle.height;
                    let axis = vec3(1., 1., rng.range(0.63, 1.24));
                    let shade = rng.range(0.69, 1.05);
                    let phase = rng.f32() * TAU;
                    let lean = vec3(rng.sym(), 0., rng.sym()) * width * 0.53;
                    // Stacks rise from the seabed after the temple is
                    // excavated. Test their full base flare and lean, even
                    // if the axis misses every chamber and bridge.
                    let reach = 2.12 * width * axis.max_element() + lean.length() + 0.47;
                    let base_point = vec3(x, y, z);
                    if self.overlaps_town(base_point, Vec3::splat(reach))
                        || self.necropolis.iter().any(|s| s.guard_radius(base_point, reach)) {
                        continue;
                    }
                    let base = self.v.len() as u32;
                    let (rows, cols) = (49u32, 48u32);
                    for i in 0..=rows {
                        let t = i as f32 / rows as f32;
                        let elev = t * ht;
                        let toe = (t - 0.24).min(0.).abs();
                        let cap = 1.0 - ramp(0.74, 1., t) * 0.57;
                        let lip = 0.13 * (phase + elev * 1.55).sin() + 0.09 * (elev * 3.41).cos();
                        let cut = ramp(1.8, 0., (y + elev - width * 0.7).abs());
                        let rad = width * cap * (0.91 + lip + 1.55 * toe - 0.28 * cut);
                        for l in 0..cols {
                            let a = TAU * l as f32 / cols as f32;
                            let (s, c) = a.sin_cos();
                            let p = vec3(c, 0., s);
                            let v = noise(
                                c + 0.36 * elev + 0.2 * j as f32,
                                s,
                                0.91,
                                self.geo.salt ^ 597,
                            );
                            let rag = 0.17 * v
                                + 0.071 * (7. * a + 0.29 * elev + phase).cos()
                                + 0.088 * (3. * a + phase).sin();
                            let mut q = vec3(x, y + elev - width * 0.7, z)
                                + lean * t
                                + axis * p * rad * (1. + rag);
                            q.y += v * 0.25 + 0.47 * c + 0.22 * (a * 3. + phase).sin();
                            let color = stone(q) * shade * (0.85 + 0.19 * rag);
                            self.push(q, color, BASALT, 0.66 + 0.33 * t);
                        }
                    }
                    for i in 0..rows {
                        for j in 0..cols {
                            let a = base + i * cols + j;
                            let b = base + i * cols + (j + 1) % cols;
                            self.quad(a, a + cols, b + cols, b);
                        }
                    }
                    for i in [0, rows] {
                        let c = base + i * cols;
                        for j in 1..cols - 1 {
                            if i == 0 {
                                self.face(c, c + j, c + j + 1)
                            } else {
                                self.face(c, c + j + 1, c + j)
                            }
                        }
                    }
                    self.finish(base);
                    for _ in 0..7 {
                        let x = x + rng.sym() * width * 1.4;
                        let z = z + rng.sym() * width * 1.4;
                        let p = vec3(x, self.sample(x, z, self.ground_end), z);
                        let r = width * rng.range(0.14, 0.78);
                        self.stone(p, vec3(r, r * rng.range(0.6, 1.7), r * 0.81), &mut rng);
                    }
                }
            }
        }
    }
}

// The desktop scene loads a 512 m pilot. Exercise its broad geography in a
// separate 2 km bathymetry survey before committing to streaming meshes.
// Neighboring regions share a deep-water seam in world coordinates.
#[cfg(test)]
mod survey {
    use super::*;
    use std::collections::VecDeque;
    fn height(seed: u64, x: f32, z: f32) -> f32 {
        let i = ((x + 256.) / 512.).floor() as i32;
        let j = ((z + 256.) / 512.).floor() as i32;
        let local = if i == 0 && j == 0 {
            seed
        } else {
            key(seed, 0x54455354424159, i, j, 0)
        };
        let (u, v) = (x - i as f32 * 512., z - j as f32 * 512.);
        let shore = preview(local, 3, 1, u, v);
        let seafloor = -118. + 3. * strata(x, z, 47., seed as u32);
        lerp(shore, seafloor, ramp(220., 252., u.abs().max(v.abs())))
    }
    #[test]
    fn two_kilometre_survey() {
        // 4 metre cells, 2,000 metres between first and last point.
        const N: usize = 501;
        for seed in [2036, 405, 1317] {
            let mut ocean = vec![false; N * N];
            for k in 0..N * N {
                let x = (k % N) as f32 * 4. - 1000.;
                let z = (k / N) as f32 * 4. - 1000.;
                let y = height(seed, x, z);
                assert!(y.is_finite() && (-122.0..=66.).contains(&y));
                ocean[k] = y < -1.2;
            }
            for x in [-768., -256., 256., 768.] {
                for z in -250..=250 {
                    let z = z as f32 * 4.;
                    assert!((height(seed, x + 0.001, z) - height(seed, x - 0.001, z)).abs() < 0.01);
                    assert!((height(seed, z, x + 0.001) - height(seed, z, x - 0.001)).abs() < 0.01);
                }
            }
            let open = ocean.iter().filter(|w| **w).count();
            let start = 264 * N + 250;
            assert!(ocean[start]);
            let mut queue = VecDeque::from([start]);
            let mut visited = 0;
            while let Some(k) = queue.pop_front() {
                if !ocean[k] {
                    continue;
                }
                ocean[k] = false;
                visited += 1;
                if k >= N {
                    queue.push_back(k - N);
                }
                if k + N < N * N {
                    queue.push_back(k + N);
                }
                if k % N > 0 {
                    queue.push_back(k - 1);
                }
                if k % N < N - 1 {
                    queue.push_back(k + 1);
                }
            }
            assert!(visited * 100 > open * 96);
            eprintln!("2 km survey seed {seed}, {visited} of {open} seawater samples connected");
        }
    }
}
