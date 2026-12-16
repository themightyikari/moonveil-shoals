//! Bluewater Shelf. Living reef limestone grows over much older volcanic
//! dikes. The white terraces recede to either side of a breached crater.
use super::*;
use glam::vec3 as v;

const BEACH: f32 = 17.;

fn footprint(x: f32, z: f32, cx: f32, cz: f32, rx: f32, rz: f32) -> f32 {
    ((x - cx).abs() - rx).max((z - cz).abs() - rz)
}
fn buoy(x: f32, z: f32) -> f32 {
    footprint(x, z, -4.5, -162., 2.5, 4.)
}
fn nursery(x: f32, z: f32) -> f32 {
    footprint(x, z, 4., -161.5, 3., 3.5)
}
fn wreck_bed(x: f32, z: f32) -> f32 {
    footprint(x, z, 1.5, -179.5, 10.5, 8.5)
}

pub(super) fn height(x: f32, z: f32) -> f32 {
    if z >= -130. {
        return kelp_height(x, z);
    }
    let drift = fbm2(x * 0.102, z * 0.126, 4, 5481) - 0.5;
    let eddies = fbm2(0.49 * x, 0.41 * z, 3, 634) - 0.5;
    let bend = x + 2.9 * drift + (z * 0.27 + 1.8).sin() * 1.18;
    let channel = smoothstep(4.75, 0.63, bend.abs());
    let inlet = smoothstep(4.2, 0.5, (x + 11.5 + drift * 2.08).abs());
    let swell = 0.32 * (z * 0.57 + x * 0.25 + 2.3 * drift).cos()
        + 0.17 * (x * 1.7 + 0.45 * z + eddies).sin();
    // Diverging crests on either side of the rip and transverse dunes
    // behind the spurs. The near slope catches raking light on each lip.
    let wave = 5.44 * z + 0.72 * x + 4.39 * drift + 0.61 * eddies + 0.23 * bend.abs();
    let fork = (x * 0.87 + z * 0.53 + drift * 4.6).cos();
    let lip = lerp(
        wave.sin(),
        (wave + 1.8 * fork + 1.5).sin(),
        smoothstep(-0.37, 0.44, fork),
    );
    let ripple = (0.042 + 0.019 * channel) * (lip + 0.22 * (wave * 2.0 + 0.84).cos());
    let shore = smoothstep(16., 31., x.abs()) * 2.35;
    let base = -5.29 + 1.39 * drift + 0.21 * eddies + swell + ripple + shore
        - 0.41 * channel
        - 0.51 * inlet;
    let mut h = lerp(-5.3, base, smoothstep(0.38, 1.55, buoy(x, z)));
    h = lerp(-4.91, h, smoothstep(0.38, 1.58, nursery(x, z)));
    h = lerp(-5.55, h, smoothstep(0.38, 1.65, wreck_bed(x, z)));
    // Thin fingers of reef project partway across the breach. The broad
    // floor drops first in the middle and the last walls fall after it.
    let rim = 188.47 + 0.021 * (x - 1.7).powi(2) + 1.41 * (drift + 0.5);
    let drop = smoothstep(rim, rim + 6.64, -z);
    h -= drop * (16.2 + drift * 5.8 + eddies * 1.8) + 8.6 * smoothstep(198., 213., -z);
    if z <= -151. {
        h
    } else {
        lerp(kelp_height(x, z), h, smoothstep(130., 151., -z))
    }
}

fn shore(x: f32, z: f32) -> Vec3 {
    v(x, height(x, z), z)
}
fn bed_frame(x: f32, z: f32, yaw: f32) -> Quat {
    let dx = height(x - 0.082, z) - height(x + 0.082, z);
    let dz = height(x, z - 0.082) - height(x, z + 0.082);
    Quat::from_rotation_arc(Vec3::Y, v(dx, 0.164, dz).normalize()) * Quat::from_rotation_y(yaw)
}
fn ray(a: f32) -> Vec3 {
    v(a.sin(), 0., a.cos())
}

// Each profile is (elevation, width, exposed fraction). In the limestone
// the swell cuts deeply into soft layers leaving projecting harder beds.
// In the basalt, wider blocks at the foot give way to narrow jointed fins.
const LIMESTONE: &[(f32, f32, f32)] = &[
    (0., 0.88, 0.09),
    (0.12, 0.97, 0.15),
    (0.20, 1., 0.34),
    (0.24, 0.96, 0.65),
    (0.29, 0.89, 0.38),
    (0.37, 0.78, 0.18),
    (0.43, 0.77, 0.13),
    (0.49, 0.94, 0.48),
    (0.53, 0.99, 0.74),
    (0.58, 0.95, 0.83),
    (0.62, 0.84, 0.55),
    (0.67, 0.71, 0.32),
    (0.74, 0.68, 0.17),
    (0.79, 0.76, 0.37),
    (0.83, 0.89, 0.55),
    (0.86, 0.91, 0.74),
    (0.91, 0.88, 0.86),
    (0.94, 0.86, 0.89),
    (0.96, 0.77, 0.78),
    (0.986, 0.74, 0.91),
    (0.998, 0.51, 0.84),
    (1., 0.23, 0.86),
    (1., 0.001, 1.),
];
const LAVA: &[(f32, f32, f32)] = &[
    (0., 1.43, 0.13),
    (0.12, 1.36, 0.26),
    (0.19, 1.14, 0.41),
    (0.32, 1.16, 0.23),
    (0.38, 1.17, 0.39),
    (0.42, 1.08, 0.54),
    (0.53, 0.89, 0.21),
    (0.56, 0.94, 0.41),
    (0.64, 0.91, 0.36),
    (0.71, 0.94, 0.37),
    (0.76, 0.85, 0.5),
    (0.83, 0.83, 0.41),
    (0.879, 0.79, 0.28),
    (0.919, 0.81, 0.46),
    (0.957, 0.75, 0.52),
    (0.981, 0.73, 0.65),
    (0.995, 0.65, 0.81),
    (1., 0.46, 0.72),
    (0.992, 0.24, 0.63),
    (1., 0.001, 0.74),
];

fn stone(m: &mut Mb, base: Vec3, size: Vec3, angle: f32, lava: bool, n: usize) {
    let profile = if lava { LAVA } else { LIMESTONE };
    let k = m.verts.len();
    let phase = 0.31 * base.z + base.x * 0.86;
    let rim_scale = size.x.min(size.z).min(3.);
    let tilt = if lava {
        0.19 + 0.11 * phase.sin()
    } else {
        0.08
    };
    let lean = ray(phase) * tilt;
    let yaw = Quat::from_rotation_y(angle);
    let dark = hex(if lava { 0x10162a } else { 0x534052 });
    let sun = hex(if lava { 0x76687e } else { 0xe4ceb0 });
    let patina = hex(if lava { 0x874f4d } else { 0x945f62 });
    let lichen = hex(if lava { 0x32685e } else { 0x77a994 });
    for &(t, r, light) in profile {
        for i in 0..n {
            let a = i as f32 * TAU / n as f32;
            let d = ray(a);
            let scallop = (a * 5. + phase).sin()
                + 0.47 * (a * 9. - phase).cos()
                + 0.23 * (a * 17. + phase * 3.).sin();
            let joint = 1. - smoothstep(0.025, 0.22, (a * 4. + 0.26 * t + phase).sin().abs());
            let reef_cut = smoothstep(0.72, 0.94, t);
            let side = if lava {
                // A hexagonal joint under the worn corners. Narrow grooves
                // persist up the full face, ending at the fractured crown.
                let cell = (a + phase).rem_euclid(TAU / 6.) - TAU / 12.;
                let rib = 0.16 * (a * 3. - phase * 1.3 + t * 1.7).cos();
                (0.866 / cell.cos()) * (0.97 + 0.079 * scallop + rib - 0.124 * joint)
            } else {
                let corner = (a + phase * 0.27).rem_euclid(TAU / 5.) - TAU / 10.;
                let eroded = (a * 3. + t * 8.1 - phase).cos();
                (0.817 / corner.cos()) * (1.008 + 0.108 * scallop + 0.073 * eroded - 0.071 * joint)
            };
            let sweep = side * r * d + lean * t;
            // Shape a fracture face in metres, independently of the depth
            // of its footing. Scaling the cap with depth produced domes on
            // the near lip and immense pointed cones on the opposite wall.
            let exposed = if lava { 7. } else { 3.15 };
            let y = size.y * t + (size.y - exposed).max(0.) * reef_cut * (1. - t);
            let local = v(sweep.x * size.x, y, sweep.z * size.z);
            let world = base + yaw * local;
            let broken = fbm3(world * 0.84, 3, 103) - 0.5;
            let chips = fbm3(world * 3.14, 2, 611) - 0.5;
            let cut = smoothstep(0.18, 0.34, -broken - 0.23 * chips);
            let rise = if lava {
                // Inclined breaks and facets cut the crown into uneven
                // steps. The jump is local to one joint, not a cone tip.
                let shear = 0.45 * (a + phase).sin() + 0.12 * scallop;
                let facet = smoothstep(-0.1, 0.14, (a * 2. + phase).cos()) - 0.5;
                (0.37 * broken + (shear + 0.38 * facet - 0.22 * joint) * reef_cut)
                    * rim_scale.min(2.4)
            } else {
                let vein = smoothstep(0.52, 0.84, (2. * a + phase).sin());
                (0.13 * (a + phase + t * 0.9).sin() + 0.29 * broken + 0.16 * chips
                    - reef_cut * (0.14 * vein + 0.13 * joint))
                    * rim_scale.min(1.35)
            };
            let scale = (0.29 * broken + 0.16 * chips - 0.149 * cut) * rim_scale * r;
            let mut p = world + yaw * d * scale;
            p.y += rise * r;
            if t == 0. {
                // Crossing the lip can cost over 15 m of elevation along
                // one section. Every outer skirt extends into solid bed.
                p.y = p.y.min(height(p.x, p.z) - 0.83);
            }
            if p.y > 5.35 {
                p.y = 5.35 + 1.24 * ((p.y - 5.35) / 1.24).tanh();
            }
            let exposed = smoothstep(0.63, 0.9, t);
            let tint = mix3(
                dark,
                sun,
                saturate(
                    light + 0.39 * chips
                        - 0.21 * joint
                        - exposed * 0.17 * smoothstep(0.15, 0.29, -broken),
                ),
            );
            let tint = mix3(tint, patina, 0.64 * smoothstep(0.045, 0.29, broken));
            let turf = smoothstep(0.15, 0.34, 0.97 * chips - broken) * smoothstep(0.51, 0.95, t);
            let tint = mix3(tint, lichen, 0.77 * turf);
            m.v(
                p,
                yaw * d,
                mul3(tint, 0.92 - 0.5 * cut + 0.26 * chips),
                ROCK,
                [0.; 4],
            );
        }
    }
    // Tangent-space normals follow the underside of each overhang. A
    // radial normal would wrongly illuminate the underside of every shelf.
    for j in 0..profile.len() {
        for i in 0..n {
            let at = |j: usize, i: usize| Vec3::from(m.verts[k + j * n + i % n].pos);
            let across = at(j, i + 1) - at(j, i + n - 1);
            let rise = at((j + 1).min(profile.len() - 1), i) - at(j.saturating_sub(1), i);
            let normal = across.cross(rise).try_normalize().unwrap_or(Vec3::Y);
            let vertex = &mut m.verts[k + j * n + i];
            vertex.nrm = normal.to_array();
            let ao = 0.62 + 0.38 * smoothstep(-0.29, 0.81, normal.y);
            for c in &mut vertex.col[..3] {
                *c *= ao;
            }
            if j > 0 {
                let a = k + (j - 1) * n + i;
                let b = k + (j - 1) * n + (i + 1) % n;
                m.quad(a as u32, b as u32, (b + n) as u32, (a + n) as u32);
            }
        }
    }
}

// A headland is made from several smaller overlapping beds. Limit the
// footprint along each axis so even the most eroded lip stays outside
// the swim corridors and the footprints of the boat, float and lobster.
fn headland(m: &mut Mb, rng: &mut Rng, x: f32, z: f32, rx: f32, rz: f32, top: f32) {
    let k = m.verts.len();
    let center = shore(x, z);
    let phase = rng.range(0., TAU);
    let angle = rng.sym() * 0.12;
    let depth = (top - center.y).max(0.44);
    let base = center - Vec3::Y * 1.22;
    stone(
        m,
        base,
        v(rx * 0.93, depth + 1.22, rz * 0.86),
        angle,
        false,
        144,
    );
    for j in 0..4 {
        let d = ray(phase + j as f32 * 1.58);
        let ratio = if j == 0 { 0.67 } else { rng.range(0.24, 0.57) };
        let p = center + v(rx * d.x, 0., rz * d.z) * 0.61;
        let shoulder = bedrock(p.x, p.z, center.y);
        let width = rng.range(0.35, 0.61);
        let axes = v(rx * width, 1.1 + depth * ratio, rz * width * 0.78);
        stone(m, shoulder, axes, angle + rng.sym() * 0.48, false, 72);
    }
    for a in &mut m.verts[k..] {
        for (i, at, w) in [(0, x, rx), (2, z, rz)] {
            let u = (a.pos[i] - at) / w;
            if u.abs() > 0.8 {
                a.pos[i] = at + w * u.signum() * (0.8 + 0.2 * ((u.abs() - 0.8) * 5.).tanh());
            }
        }
    }
}

fn bedrock(x: f32, z: f32, grade: f32) -> Vec3 {
    v(x, height(x, z).min(grade) - 1.1, z)
}

// Jointed volcanic spires alternate with low passages of open blue water.
// Farther down the slope, narrower parallel dikes echo each major outcrop.
fn pinnacles(m: &mut Mb, rng: &mut Rng) {
    for (x, z, width, crest) in [
        (-20.4, -143.6, 3.5, 1.4),
        (-22.8, -157.2, 4.2, 3.7),
        (-18.7, -167.8, 2.95, 4.75),
        (-22.8, -171.1, 3.22, 2.8),
        (-20., -181.3, 3.12, 2.16),
        (-18.1, -193.1, 3.71, 5.9),
        (-14.4, -201.2, 4.21, 1.96),
        (-8.82, -207.37, 4.48, -2.63),
        (9.57, -204.93, 3.81, -0.89),
        (15.28, -198.4, 4.53, 3.7),
        (19.74, -192.6, 3.85, 5.63),
        (22.61, -182.1, 4.5, 1.8),
        (17.9, -172.1, 2.7, 3.81),
        (21.4, -162.7, 3.2, 2.25),
        (19.3, -151.8, 3.5, 4.41),
        (23.4, -143.1, 4., 2.05),
    ] {
        let k = m.verts.len();
        let angle = rng.range(0., TAU);
        let mut base = shore(x, z) - Vec3::Y * 2.8;
        if z < -191. {
            base.y = base.y.min(-29.);
        }
        let high = (crest - base.y).max(2.);
        stone(m, base, v(width, high, width * 0.82), angle, true, 120);
        for i in 0..5 {
            let d = ray(angle + (i as f32 + rng.sym() * 0.19) * TAU / 5.);
            let p = base + d * width * rng.range(0.59, 1.2);
            let mut foot = shore(p.x, p.z) - Vec3::Y * 2.3;
            if z < -191. {
                foot.y = foot.y.min(-29.);
            }
            let r = width * rng.range(0.32, 0.61);
            let h = lerp(base.y, crest, rng.range(0.52, 1.03)) - foot.y;
            stone(
                m,
                foot,
                v(r, h.max(1.42), r * 0.93),
                angle + rng.sym() * 0.3,
                true,
                68,
            );
        }
        // Sea stacks sit outside the western passage or beyond the shelf.
        for a in &mut m.verts[k..] {
            if x < -17. && a.pos[0] > -15.6 {
                a.pos[0] = -15.6 + 0.91 * ((a.pos[0] + 15.6) / 0.91).tanh();
            }
            if x > 17. && a.pos[0] < 14.75 {
                a.pos[0] = 14.75 - 0.94 * ((14.75 - a.pos[0]) / 0.94).tanh();
            }
        }
    }
}

// In plan the caldera is a horseshoe with two broken ends. Narrow
// transverse fins project into the basin. The wall across the water is
// farther away, lower, and seen between the two ends in blue silhouette.
fn breach(m: &mut Mb) {
    let mut rng = Rng::new(1268614);
    for (x, z, rx, rz, apex, yaw) in [
        (-26.8, -204.9, 9.8, 6.04, 1.64, 0.9),
        (-22.8, -212.3, 7.7, 5.9, 0.82, 0.51),
        (-13.3, -209.8, 6.33, 4.83, -5.84, 0.38),
        (-1.73, -210.5, 7.45, 5.91, -15.7, 0.13),
        (11.16, -209.8, 5.78, 5.4, -6.78, -0.65),
        (22.11, -211.9, 7.41, 5.7, -3.45, -0.87),
        (26.4, -205.4, 8.53, 5.9, 1.71, -0.98),
        (-12.54, -203.4, 5.28, 4.99, -7.8, 0.88),
        (-5.7, -204.2, 3.93, 2.68, -10.2, 0.34),
        (7.9, -201.86, 5.72, 3.77, -5.82, -0.52),
    ] {
        let base = v(x, -38., z);
        let q = Quat::from_rotation_y(yaw);
        stone(m, base, v(rx, apex + 38., rz), yaw, true, 88);
        // A chain of staggered shoulders splits up each long cliff.
        // Concentrate them on the water side where the fault is exposed.
        for i in 0..5 {
            let along = (i as f32 - 2.) * 0.39 + 0.09 * rng.sym();
            let p = base + q * v(rx * along, 0., rz * rng.range(0.46, 0.86));
            let w = rx * rng.range(0.21, 0.36);
            let h = apex + 38. - rng.range(-1.37, 6.2) - along.abs() * 1.42;
            stone(m, p, v(w, h, w * 1.13), yaw + 0.16 * rng.sym(), true, 48);
        }
    }

    // Truncated lava ledges interrupt the drop close to the diver. They
    // are set into the lip rather than laid across the mouth of the gulf.
    for (x, z, w, top, yaw) in [
        (-11.8, -193.53, 2.64, -4.31, 0.87),
        (-8.05, -195.91, 2.83, -6.88, 0.74),
        (-5.8, -195.22, 1.47, -8.5, 0.38),
        (-2.98, -196.68, 2.98, -14.2, 0.17),
        (4.31, -195.67, 2.21, -12.86, -0.28),
        (7.43, -196.15, 3.84, -7.72, -0.43),
        (11.82, -193.81, 3.48, -5.37, -1.19),
    ] {
        let p = v(x, -28.7, z);
        stone(m, p, v(w * 1.28, top - p.y, w * 0.84), yaw, true, 76);
        let off = Quat::from_rotation_y(yaw) * v(-w * 0.31, 0., -w * 0.52);
        let t = w * 0.76;
        stone(
            m,
            p + off,
            v(t, top - p.y - 1.67, t * 0.84),
            yaw + 0.43,
            true,
            44,
        );
        stone(
            m,
            p - off,
            v(t, top - p.y - 3.2, t * 0.76),
            yaw - 0.31,
            true,
            44,
        );
    }
}

fn shelves(m: &mut Mb, rng: &mut Rng) {
    for (x, z, rx, rz, top) in [
        // Near shelves for the clam gardens. Leave the centre of the
        // white sand basin clear and frame the orange rescue buoy.
        (-6.7, -155., 2.4, 2.13, -3.19),
        (6.4, -155.8, 1.94, 1.87, -3.65),
        (-8.11, -162., 0.92, 3.68, -2.24),
        (9.8, -162., 2.1, 3.75, -1.23),
        (-6.7, -168.6, 1.9, 1.99, -2.91),
        (6.8, -168., 2.2, 2.11, -2.64),
        (13.3, -175.3, 1.12, 3.36, -2.72),
        (-5.14, -143.7, 2.25, 3.05, -2.06),
        (8.72, -144.3, 3.04, 3.27, -2.4),
        (13.58, -153.57, 3.54, 3.9, -0.68),
        (-8.58, -148.19, 0.79, 0.81, -3.23),
        (12.96, -167.5, 1.56, 2.89, -3.08),
    ] {
        headland(m, rng, x, z, rx, rz, top);
    }
    // Terraces turn down the slope at the crater breach. Vary their
    // footprint, spacing and elevation independently on the two banks.
    for i in 0..8 {
        let t = i as f32;
        let z = -143.8 - t * 6.53;
        let west = -18.55 + 0.48 * (1.71 * t).sin();
        let east = 18.6 + 0.65 * (1.92 * t).cos();
        headland(m, rng, west, z, 3.75, 4.78, -1.8 + 1.9 * (t * 1.91).cos());
        headland(
            m,
            rng,
            east,
            z - 0.98,
            3.93,
            4.94,
            -0.83 + 1.71 * (t * 2.47).sin(),
        );
    }
    // View from over the lip. A submerged wall of broken limestone
    // descends into the blue, well behind the plane's resting place.
    for j in 0..11 {
        let x = -13. + 2.99 * j as f32;
        let z = -192.94 - 0.018 * (x - 1.31).powi(2) + 0.57 * (x * 1.74).cos();
        let gap = smoothstep(6.42, 1.21, (x - 0.4).abs());
        let crown = -5.9 - rng.range(0., 1.56) - 5.46 * gap;
        let root = v(x, height(x, z - 3.).min(-24.) - 1.9, z);
        let r = rng.range(1.73, 2.68);
        stone(
            m,
            root,
            v(r * 1.29, crown - root.y, r * 0.94),
            rng.sym() * 0.49,
            false,
            96,
        );
        let q = root + v(1.44, -1.2, -2.18);
        stone(
            m,
            q,
            v(r * 0.71, crown - q.y - 3.72, r * 0.76),
            0.15,
            true,
            56,
        );
    }
    pinnacles(m, rng);
    breach(m);
}
// Bleached sand-dollar tests with five paired rows of pores. A low dome
// and a rolled rim follow the sand rather than floating above a ripple.
fn dollar(m: &mut Mb, x: f32, z: f32, r: f32, turn: f32) {
    dollar_at(m, x, z, r, turn, shore)
}

// The same shell can rest on an island shelf or the original Pacific sand.
pub(super) fn dollar_at(
    m: &mut Mb,
    x: f32,
    z: f32,
    r: f32,
    turn: f32,
    shore: impl Fn(f32, f32) -> Vec3,
) {
    const N: usize = 150;
    let first = m.verts.len();
    let yaw = Quat::from_rotation_y(turn);
    let shell = hex(0xfff5d8);
    let seam = hex(0xa6734f);
    let deep = hex(0x572f25);
    let rings = [
        0.008, 0.11, 0.19, 0.26, 0.32, 0.4, 0.48, 0.56, 0.64, 0.71, 0.79, 0.88, 0.95, 1., 0.97,
    ];
    for (j, &t) in rings.iter().enumerate() {
        for i in 0..N {
            let a = TAU * i as f32 / N as f32;
            let local = a.rem_euclid(TAU / 5.) - PI / 5.;
            let along = t * local.cos();
            let across = t * local.sin();
            let petal = ((along - 0.391) / 0.292).hypot(across / 0.116);
            let flower = 1. - smoothstep(0.12, 0.39, (petal - 0.91).abs());
            let pores = 0.55 + 0.45 * (92. * along).cos();
            let notch = smoothstep(0.4, 0.99, t) * (0.5 + 0.5 * (a * 5.).cos()).powi(5);
            let extent = 1. - 0.065 * notch + 0.016 * (a * 8.).sin();
            let q = ray(a) * extent * t * v(1., 0., 0.926);
            let delta = yaw * q * r;
            let groove = smoothstep(0.39, 0.68, t)
                * smoothstep(0.96, 0.84, t)
                * smoothstep(0.054, 0.004, across.abs());
            let h = if j == rings.len() - 1 {
                -0.11
            } else {
                0.045 + 0.164 * (1. - t * t).max(0.).sqrt() + flower * 0.012 - 0.039 * groove
            };
            let p = shore(x + delta.x, z + delta.z) + Vec3::Y * h * r;
            let grain = 0.95 + 0.071 * (t * 73. + a * 5.).sin();
            let dye = mix3(
                mix3(shell, seam, flower * (0.43 + 0.53 * pores)),
                deep,
                groove,
            );
            let n = yaw * (q * (0.38 * t + smoothstep(0.86, 1., t) * 1.24) + Vec3::Y).normalize();
            m.v(p, n, mul3(dye, grain), BEACH, [0.; 4]);
            if j > 0 {
                let k = (first + (j - 1) * N) as u32;
                let a = k + i as u32;
                let b = k + ((i + 1) % N) as u32;
                m.quad(a, a + N as u32, b + N as u32, b);
            }
        }
    }
    for j in 0..5 {
        let a = (j as f32 + 0.5) * TAU / 5.;
        let points: Vec<_> = (0..=24)
            .map(|i| {
                let t = i as f32 * TAU / 24.;
                let q = ray(a) * (0.391 + 0.267 * t.cos()) + ray(a + PI * 0.5) * (0.097 * t.sin());
                let delta = yaw * (q * v(1., 0., 0.926)) * r;
                let h = 0.05 + 0.164 * (1. - q.length_squared()).sqrt();
                shore(x + delta.x, z + delta.z) + Vec3::Y * h * r
            })
            .collect();
        tube(
            m,
            &points,
            &[r * 0.015; 25],
            6,
            &|t| mix3(seam, deep, 0.6 * (t * TAU * 12.).sin().abs()),
            BEACH,
            &|_| [0.; 4],
            false,
        );
    }
}

// Disarticulated scallops. Arched radial ribs end in a toothed margin.
pub(super) fn fan_shell(m: &mut Mb, root: Vec3, q: Quat, r: f32, warm: bool) {
    let k = m.verts.len() as u32;
    const N: u32 = 49;
    for j in 0..10 {
        let t = j as f32 / 9.;
        for i in 0..N {
            let u = 2. * i as f32 / (N - 1) as f32 - 1.;
            let a = u * 1.07;
            let stripe = (u * PI * 11.).cos();
            let length = (1. + 0.046 * stripe) * (0.08 + t * 0.94);
            let x = a.sin() * length + u * 0.13 * (1. - t).powi(4);
            let z = a.cos() * length - 0.52;
            let y = 0.39 * (PI * t).sin() * (1. - 0.83 * u * u) + 0.058 * stripe * t - 0.03;
            let n = q * v(
                0.66 * u + 0.31 * (u * PI * 11.).sin(),
                1.,
                -0.95 * (PI * t).cos(),
            )
            .normalize();
            let rust = if warm { 0xd95437 } else { 0x99555d };
            let line = smoothstep(0.25, 0.73, t) * saturate(0.58 + 0.41 * stripe);
            let dye = mix3(hex(0xfff1cd), hex(rust), line);
            m.v(root + q * v(x, y, z) * r, n, dye, BEACH, [0.; 4]);
            if j > 0 && i > 0 {
                let a = k + j * N + i;
                m.quad(a - N - 1, a - 1, a, a - N);
            }
        }
    }
}

// Spiral shells have a flared aperture, a cream lip and a banded whorl.
// A cross section travels around the spire with decreasing radius.
pub(super) fn top_shell(m: &mut Mb, root: Vec3, q: Quat, r: f32) {
    const N: u32 = 14;
    let k = m.verts.len() as u32;
    for j in 0..=60 {
        let t = j as f32 / 60.;
        let a = t * TAU * 3.42;
        let major = ray(a);
        let size = (1. - t).powf(1.21);
        let center = major * size * 0.46 + Vec3::Y * (0.14 + 1.07 * t);
        for i in 0..N {
            let b = TAU * i as f32 / N as f32;
            let n = major * b.cos() + Vec3::Y * b.sin();
            let ridge = 0.038 * (b * 5. + 0.5 * a).cos() + 0.023 * (a * 6.).sin();
            let p =
                center + n * (0.004 + size * (0.42 + ridge)) + n * 0.068 * smoothstep(0.047, 0., t);
            let band = (a * 6. + 0.53 * (b * 4.).sin() + b * 1.5).cos();
            let tone = mix3(
                hex(0xffe6b5),
                hex(0x963c25),
                smoothstep(0., 0.61, band) * smoothstep(0., 0.058, t),
            );
            m.v(root + q * p * r, q * n, tone, BEACH, [0.; 4]);
            if j > 0 {
                let b = k + (j - 1) * N;
                let c = b + (i + 1) % N;
                m.quad(b + i, b + i + N, c + N, c);
            }
        }
    }
}

fn shell_bar(m: &mut Mb, rng: &mut Rng) {
    for (x, z, r) in [
        (-1.24, -155.36, 0.41),
        (-2.13, -155.63, 0.244),
        (-1.83, -154.78, 0.19),
        (0.146, -156.54, 0.32),
        (2.1, -154.68, 0.21),
        (-2.82, -157.62, 0.31),
        (-0.61, -161.23, 0.27),
        (4.26, -156.76, 0.39),
        (-8.37, -158.05, 0.31),
        (-11.13, -156.94, 0.25),
        (-2.4, -167.54, 0.34),
        (1.11, -168.67, 0.29),
    ] {
        dollar(m, x, z, r, rng.range(0., TAU));
    }
    for (i, (x, z, r)) in [
        (-0.57, -155.03, 0.264),
        (-1.78, -155.19, 0.18),
        (-0.69, -155.9, 0.165),
        (-1.19, -156.21, 0.171),
        (-2.02, -155.11, 0.18),
        (-0.21, -154.8, 0.128),
    ]
    .into_iter()
    .enumerate()
    {
        let q = bed_frame(x, z, rng.range(0., TAU));
        if i % 3 == 0 {
            top_shell(m, shore(x, z), q, r);
        } else {
            fan_shell(m, shore(x, z), q, r, i % 2 == 0);
        }
    }
    let tiny = icosphere(0);
    let worn = icosphere(1);
    let shades = [
        0xc2b3ac, 0xfadfb2, 0x514e59, 0xfff5de, 0xf1ad85, 0x8d9c84, 0xc0976e,
    ];
    for arc in 0..460 {
        let x0 = rng.range(-16.64, 18.1);
        let z0 = rng.range(-188.3, -140.2);
        let turn = rng.sym() * 0.71;
        let scale = rng.range(0.079, 0.214);
        for j in 0..12 {
            let d = rng.sym() * 1.47;
            let x = x0 + d;
            let z = z0 + turn * d + 0.43 * d * d + rng.sym() * 0.17;
            if buoy(x, z) < 0.33
                || nursery(x, z) < 0.33
                || wreck_bed(x, z) < 0.33
                || (x + 1.24).hypot(z + 155.36) < 1.19
            {
                continue;
            }
            let q = bed_frame(x, z, turn + rng.sym() * 1.43);
            let p = shore(x, z);
            let r = scale * if j == 0 { 1. } else { rng.range(0.13, 0.55) };
            if j == 0 && arc % 3 == 1 {
                if arc % 9 == 1 {
                    top_shell(m, p, q, r);
                } else {
                    fan_shell(m, p, q, r, arc % 2 == 0);
                }
                continue;
            }
            let (verts, idx) = if j == 0 { &worn } else { &tiny };
            let k = m.verts.len() as u32;
            let axes = v(r, r * rng.range(0.22, 0.66), r * rng.range(0.27, 0.87));
            let dye = hex(shades[rng.below(shades.len())]);
            for &d in verts {
                let pos = p + q * (d * axes) * rng.range(0.82, 1.15);
                m.v(
                    pos,
                    q * (d / axes).normalize(),
                    mul3(dye, 0.77 + 0.25 * d.y),
                    BEACH,
                    [0.; 4],
                );
            }
            for &[a, b, c] in idx {
                m.tri(k + a, k + b, k + c);
            }
        }
    }
}
pub(super) fn build(m: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x6fc012);
    shelves(m, &mut rng);
    shell_bar(m, &mut rng);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_breach_has_two_clear_swims_and_level_berths() {
        for i in -17..=19 {
            let x = i as f32;
            assert_eq!(height(x, -130.), kelp_height(x, -130.));
            assert!((height(x, -130.001) - height(x, -130.)).abs() < 0.01);
        }
        for (x0, x1, z0, z1, h) in [
            (1, 7, -165, -158, -4.91),
            (-7, -2, -166, -158, -5.30),
            (-9, 12, -188, -171, -5.55),
        ] {
            for i in x0 * 4..=x1 * 4 {
                for j in z0 * 4..=z1 * 4 {
                    assert_eq!(height(i as f32 * 0.25, j as f32 * 0.25), h);
                }
            }
        }
        assert!(height(0., -197.) < -17.);
        let mut m = Mb {
            verts: Vec::new(),
            idx: Vec::new(),
        };
        build(&mut m, 7);
        eprintln!(
            "Atoll: {} vertices and {} triangles",
            m.verts.len(),
            m.idx.len() / 3
        );
        assert!(m.verts.len() < 780_000);
        assert!(m.idx.iter().all(|&k| (k as usize) < m.verts.len()));
        for a in m.verts {
            let p = Vec3::from(a.pos);
            assert!(p.is_finite() && p.y < crate::scene::SURFACE_Y);
            assert!(Vec3::from(a.nrm).is_normalized());
            if p.y >= -2. {
                assert!(p.z < -190. || (p.x + 11.5).abs() > 2., "west lane {p:?}");
                assert!(
                    !(-170.0..=-143.).contains(&p.z) || p.x.abs() > 2.,
                    "central lane {p:?}"
                );
                assert!(
                    !(-13.0..=4.).contains(&p.x) || (p.z + 151.).abs() > 2.,
                    "crossing {p:?}"
                );
            }
        }
    }
}
