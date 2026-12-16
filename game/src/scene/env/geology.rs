//! Broken bedding planes, jointed ledges and the rubble beneath them.
//! All material variation is baked at tank construction, with no extra draw calls.
use super::*;

// Ray intersection with a ring of uneven fracture planes. Keep the same
// joints from the foot to the crown, then weather the exposed edges.
fn joint_radius(dir: Vec3, planes: &[Vec3]) -> f32 {
    1.0 / planes
        .iter()
        .fold(0.84_f32, |m, plane| m.max(plane.dot(dir)))
}

fn stratum(
    mb: &mut Mb,
    center: Vec3,
    axes: Vec3,
    tilt: Quat,
    seed: u32,
    sides: u32,
    layers: usize,
) {
    let mut rng = Rng::new(u64::from(seed) * 7919 + 47);
    let tone = rng.f32();
    let stone = mix3(hex(0x413863), hex(0x203455), tone);
    let offset = Vec3::new(rng.sym(), rng.sym(), rng.sym()) * 15.;
    let mut planes = [Vec3::ZERO; 8];
    for (i, n) in planes.iter_mut().enumerate() {
        let a = (i as f32 + rng.sym() * 0.28) * TAU / 8.;
        *n = Vec3::new(a.cos(), 0., a.sin()) / rng.range(0.74, 1.06);
    }
    // Local height, width, relative light. Undercuts darken just beneath
    // each shelf. Slabs step slightly in and out as softer layers erode.
    let mut rings = vec![(-1.02, 0.80, 0.57), (-0.50, 1.01, 0.76)];
    let mut width = 1.0_f32;
    for j in 1..layers {
        let k = (j as f32 + 0.2 * rng.sym()) / layers as f32;
        let h = -0.44 + 1.21 * k;
        let next = 1.01 - 0.16 * k + 0.10 * rng.sym();
        let recess = rng.range(0.05, 0.105);
        rings.extend([
            (h - 0.070, width, 0.99),
            (h - 0.023, width - 0.020, 1.09),
            (h, width.min(next) - recess, 0.70),
            (h + 0.042, next - 0.013, 0.84),
        ]);
        width = next;
    }
    rings.extend([
        (0.77, width, 0.98),
        (0.89, width * 0.90, 1.11),
        (0.95, width * 0.75, 1.09),
        (0.99, width * 0.49, 1.01),
        (1.0, width * 0.23, 1.03),
    ]);
    let begin = mb.verts.len() as u32;
    let joints = rng.range(0., TAU);
    let lean = Vec3::new(rng.sym() * 0.16, 0., rng.sym() * 0.12);
    let face = Vec3::new(joints.cos(), 0., joints.sin());
    for (h, w, shade) in rings.iter().copied() {
        for i in 0..sides {
            let a = i as f32 * TAU / sides as f32;
            let dir = Vec3::new(a.cos(), 0., a.sin());
            let p = dir * w;
            let q = p + Vec3::Y * h;
            let coarse = fbm3(q * 1.65 + offset, 2, seed) - 0.5;
            let chip = fbm3(q * 5.2 + offset, 2, seed + 73) - 0.5;
            // Break the silhouette through several beds along oblique joints.
            let split = (a * 2.5 + joints + h * 0.18).sin().abs();
            let seam = 1. - smoothstep(0., 0.28, split);
            let radius =
                joint_radius(dir, &planes) * (1. + 0.32 * coarse + 0.16 * chip - seam * 0.17);
            let mut local = p * radius + lean * h;
            let crown = smoothstep(0.53, 0.97, h);
            let broken = smoothstep(0.02, 0.62, p.dot(face) + coarse * 0.55);
            local.y = h + 0.21 * coarse + 0.057 * chip - crown * (0.23 * broken + 0.09 * seam * w);
            let color = mul3(
                stone,
                shade * (1. + 0.36 * chip + 0.24 * coarse - 0.24 * seam * w),
            );
            mb.v(
                center + tilt * (local * axes),
                Vec3::ZERO,
                color,
                ROCK,
                [0.; 4],
            );
        }
    }
    let top = mb.v(
        center + tilt * ((Vec3::Y + lean) * axes),
        tilt * Vec3::Y,
        stone,
        ROCK,
        [0.; 4],
    );
    let bottom = mb.v(
        center - tilt * Vec3::Y * (1.05 * axes.y),
        tilt * -Vec3::Y,
        mul3(stone, 0.55),
        ROCK,
        [0.; 4],
    );
    let n = rings.len() as u32;
    // Differentiate the actual beveled surfaces, retaining the shadowed
    // underside normal where a ledge turns back against the cliff face.
    for j in 0..n {
        for i in 0..sides {
            let at = begin + j * sides + i;
            let next = begin + j * sides + (i + 1) % sides;
            let prev = begin + j * sides + (i + sides - 1) % sides;
            let above = if j + 1 == n { top } else { at + sides };
            let below = if j == 0 { bottom } else { at - sides };
            let pos = |k: u32| Vec3::from_array(mb.verts[k as usize].pos);
            let normal = (pos(above) - pos(below))
                .cross(pos(next) - pos(prev))
                .normalize_or_zero();
            mb.verts[at as usize].nrm = normal.to_array();
            if j == 0 {
                mb.tri(at, next, bottom);
            }
            if j + 1 == n {
                mb.tri(at, top, next);
            } else {
                mb.quad(at, above, next + sides, next);
            }
        }
    }
}

// Blocks detached at joints have planar shear faces. Intersect the radial
// mesh with oblique half spaces, then break the crest along one deep split.
fn fractured(mb: &mut Mb, center: Vec3, axes: Vec3, tilt: Quat, seed: u32, level: u32) {
    let mut rng = Rng::new(u64::from(seed) * 37 + 911);
    let (directions, faces) = icosphere(level);
    let stone = mix3(hex(0x403665), hex(0x26354f), rng.f32());
    let mut cuts = [Vec3::ZERO; 11];
    for (i, n) in cuts[..7].iter_mut().enumerate() {
        let a = (i as f32 + rng.sym() * 0.34) * TAU / 7.;
        *n = Vec3::new(a.cos(), rng.range(-0.27, 0.58), a.sin()) / rng.range(0.68, 1.02);
    }
    let drift = rng.sym() * 0.60;
    cuts[7] = Vec3::new(drift, 1., rng.sym() * 0.48) / rng.range(0.77, 0.99);
    cuts[8] = Vec3::new(-drift * 1.7, 0.93, rng.range(0.4, 0.92)) / rng.range(0.84, 1.13);
    cuts[9] = Vec3::new(-0.2, -1.15, 0.04);
    cuts[10] = Vec3::new(rng.sym(), 0.63, -0.76);
    let slit = Vec3::new(1., rng.sym() * 0.62, rng.sym() * 0.7).normalize();
    let fault = rng.sym() * 0.48;
    let origin = Vec3::new(rng.sym(), rng.sym(), rng.sym()) * 27.;
    let first = mb.verts.len() as u32;
    let points: Vec<_> = directions
        .into_iter()
        .map(|d| {
            let rock = fbm3(d * 1.74 + origin, 3, seed) - 0.5;
            let grain = fbm3(d * 5.9 + origin, 2, seed + 166) - 0.5;
            let line = (d.dot(slit) + fault + rock * 0.21).abs();
            let split = smoothstep(0.18, 0., line) * smoothstep(-0.5, 0.44, d.z + d.y);
            let radial = joint_radius(d, &cuts) * (1. + rock * 0.47 + grain * 0.23 - split * 0.39);
            let pos = center + tilt * (d * axes * radial);
            let light = (0.90 + 0.22 * d.y + 0.41 * grain + 0.19 * rock) * (1. - 0.47 * split);
            mb.v(pos, Vec3::ZERO, mul3(stone, light), ROCK, [0.; 4]);
            pos
        })
        .collect();
    for (i, n) in smooth_normals(&points, &faces, center)
        .into_iter()
        .enumerate()
    {
        mb.verts[first as usize + i].nrm = n.to_array();
    }
    for [a, b, c] in faces {
        mb.tri(first + a, first + b, first + c);
    }
}

pub(super) fn outcrop(mb: &mut Mb, center: Vec3, axes: Vec3, seed: u32) {
    let mut rng = Rng::new(u64::from(seed) * 163 + 7);
    let tilt = Quat::from_rotation_y(rng.range(-0.57, 0.57))
        * Quat::from_rotation_z(rng.range(0.07, 0.29) * if center.x < 0. { 1. } else { -1. })
        * Quat::from_rotation_x(rng.range(-0.16, 0.13));
    let span = contour_radius(center, axes);
    let foreground = center.z > 0.;
    let axes = if center.x.abs() < 3. {
        axes * Vec3::new(0.83, 0.65, 0.88)
    } else {
        axes
    };
    if seed % 4 == 0
        || (4100..4400).contains(&seed)
        || matches!(seed, 100 | 202 | 287 | 3471 | 3897)
    {
        stratum(
            mb,
            center,
            axes,
            tilt,
            seed,
            ((span * 0.56).ceil() as u32).clamp(46, 108),
            4 + rng.below(3),
        );
    } else {
        let fall = tilt * Quat::from_rotation_z(rng.sym() * if foreground { 0.16 } else { 0.40 });
        fractured(
            mb,
            center,
            axes,
            fall,
            seed,
            if span > 270. { 5 } else { 4 },
        );
    }
    // Slipped adjoining fragments throw a broken shadow at the base of
    // the parent block instead of reading as a single rounded boulder.
    for side in [-1., 1.] {
        let p = center
            + tilt * (axes * Vec3::new(side * rng.range(0.40, 0.68), 0., rng.range(0.32, 0.68)));
        let size = axes
            * Vec3::new(
                rng.range(0.27, 0.60),
                rng.range(0.27, 0.83),
                rng.range(0.31, 0.56),
            );
        let foot = Vec3::new(p.x, floor_height(p.x, p.z) + size.y * 0.26, p.z);
        let fall = tilt
            * Quat::from_rotation_z(side * rng.range(-0.61, 0.35))
            * Quat::from_rotation_x(rng.sym() * 0.38);
        fractured(
            mb,
            foot,
            size,
            fall,
            seed + if side < 0. { 301 } else { 641 },
            if contour_radius(foot, size) > 118. {
                4
            } else {
                3
            },
        );
    }
}

pub(super) fn rubble(mb: &mut Mb, center: Vec3, axes: Vec3, seed: u32, level: u32) {
    let (dirs, faces) = icosphere(level);
    let mut rng = Rng::new(u64::from(seed) * 7163 + 41);
    let rot = Quat::from_rotation_y(rng.range(0., TAU)) * Quat::from_rotation_z(rng.sym() * 0.18);
    let stone = mix3(hex(0x30314d), hex(0x62598b), rng.f32());
    let start = mb.verts.len() as u32;
    let cut = Vec3::new(rng.sym(), 0.56, rng.sym()).normalize();
    let pos: Vec<_> = dirs
        .iter()
        .map(|&d| {
            let edge = d
                .abs()
                .max_element()
                .max(0.80 * d.length())
                .max(1.26 * cut.dot(d));
            center
                + rot
                    * (d * ((0.81 + 0.19 * (fbm3(d * 2.52, 2, seed) - 0.5)) / (edge * 0.71 + 0.29))
                        * axes)
        })
        .collect();
    for (p, normal) in pos.iter().zip(smooth_normals(&pos, &faces, center)) {
        mb.v(
            *p,
            normal,
            mul3(stone, 0.84 + 0.19 * normal.y),
            ROCK,
            [0.; 4],
        );
    }
    for [a, b, c] in faces {
        mb.tri(start + a, start + b, start + c);
    }
}

pub(super) fn shelves(mb: &mut Mb, seed: u64) {
    // A broken, receding horseshoe. The centre stays open, with tall shoulders
    // behind the existing reef and progressively lower ledges towards the pass.
    let ridge = [
        (-26.0, -25.4, 5.8, 4.4, 3.8),
        (-20.6, -27.7, 5.4, 5.8, 3.9),
        (-14.2, -28.5, 4.7, 3.8, 3.0),
        (-11.1, -35.0, 5.0, 2.3, 3.7),
        (-19.5, -40.2, 5.1, 2.9, 3.8),
        (13.5, -34.5, 5.9, 2.6, 3.3),
        (19.0, -32.0, 6.6, 4.4, 3.8),
        (24.0, -26.8, 5.7, 4.8, 4.3),
        (28.7, -25.9, 4.3, 3.2, 3.2),
        (15.4, -25.2, 4.7, 3.1, 3.7),
        (-7.8, -38., 3.7, 2.3, 2.7),
        (-3.9, -43., 2.45, 1.38, 2.),
        (16.9, -40.1, 4.1, 2.48, 3.1),
        (2.7, -37., 1.85, 1.35, 1.6),
        (2.9, -31., 2.8, 1.27, 1.5),
    ];
    for (i, (x, z, w, h, d)) in ridge.into_iter().enumerate() {
        let foot = Vec3::new(x, floor_height(x, z) + h * 0.27, z);
        outcrop(mb, foot, Vec3::new(w, h, d), 3400 + 71 * i as u32);
    }

    // Gravity sorts fragments at the toes of the ridges. A private seed
    // leaves all plant, sponge and coral placement in the tank unchanged.
    let mut rng = Rng::new(seed ^ 0x703f_9981);
    for (i, (x, z, spread)) in [
        (-7.8, -5.2, 1.7),
        (-10.8, -2.1, 1.6),
        (-6.8, 0.96, 1.72),
        (-9.0, -12.3, 2.4),
        (8.6, -6.1, 1.8),
        (9.8, -2.8, 1.42),
        (6.95, 0.83, 1.75),
        (8.4, -14.2, 2.4),
        (-3.4, -16.3, 2.0),
        (3.3, -14.0, 1.8),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..19 {
            let a = rng.range(0., TAU);
            let reach = rng.f32().sqrt();
            let x = x + spread * reach * a.cos();
            let z = z + spread * reach * a.sin() * 0.72;
            let r = rng.range(0.055, 0.38) * (1.2 - reach * 0.7);
            let shape = Vec3::new(rng.range(0.95, 1.7), rng.range(0.38, 0.79), 1.) * r;
            let center = Vec3::new(x, floor_height(x, z) + shape.y * 0.24, z);
            rubble(
                mb,
                center,
                shape,
                7100 + 103 * i as u32 + j,
                if r > 0.23 { 2 } else { 1 },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geology_budget_and_normals() {
        let scene = super::super::build(7);
        let stone: Vec<_> = scene.verts.iter().filter(|v| v.col[3] == ROCK).collect();
        let height = stone.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max);
        println!(
            "Visible geology: {} vertices, tallest point {:.2}",
            stone.len(),
            height
        );
        // Keep the original four reefs' limit. The outer karst and the
        // limestone arch have a separate allowance on the lagoon side.
        let canyon = stone.iter().filter(|v| v.pos[2] < -353.).count();
        assert!(
            (45_000..480_000).contains(&canyon),
            "Abyss rock vertices {canyon}"
        );
        let vents = stone.iter().filter(|v| v.pos[2] < -280.).count() - canyon;
        let shallows = stone.iter().filter(|v| v.pos[2] < -205.).count() - vents - canyon;
        assert!(
            (80000..430000).contains(&vents),
            "Ember rock vertices {vents}"
        );
        assert!((80_000..1_750_000).contains(&(stone.len() - shallows - vents - canyon)));
        assert!(
            (80_000..365_000).contains(&shallows),
            "Lagoon-side rock vertices {shallows}"
        );
        assert!(height < crate::scene::SURFACE_Y);
        for v in stone {
            assert!(Vec3::from_array(v.pos).is_finite());
            assert!(Vec3::from_array(v.nrm).is_normalized());
        }
    }
}

// A different sediment shelf on each side of the swim lane. The strata
// sit on each terrain mesh, so their feet and DXR silhouettes coincide.
pub(super) fn margins(mb: &mut Mb, bed: super::floors::Bed, reef: crate::scene::Reef) {
    let k = reef as usize;
    let (left, right) = [
        (0.91, 0.62),
        (1.58, 0.93),
        (1.21, 0.86),
        (1.31, 1.63),
        (0.54, 0.74),
        (1.0, 0.73),
        (0.72, 1.16),
    ][k];
    for (i, (x, z, w, h, d)) in [
        (-9.60, 1.35, 2.26, 1.18, 1.04),
        (9.36, 1.53, 1.87, 1.06, 0.89),
        (-7.23, 1.23, 0.89, 0.54, 0.64),
        (7.22, 1.02, 1., 0.51, 0.57),
    ]
    .into_iter()
    .enumerate()
    {
        let a = (k as f32 * 3.45 + i as f32 * 2.93).sin();
        let h = h * if x < 0. { left } else { right };
        let (foot, _) = bed.anchor(mb, x + 0.5 * a, z + 0.48 * a, 0.);
        formation(
            mb,
            reef,
            foot + Vec3::Y * h * 0.18,
            Vec3::new(w * (1. + 0.22 * a), h, d),
            6001 + 103 * k as u32 + 71 * i as u32,
        );
    }
}

// Resolve the silhouette with the angular span seen from the wallpaper camera.
// The requested level follows projected radius, even for distant headlands.
fn contour_radius(p: Vec3, axes: Vec3) -> f32 {
    let depth = (crate::scene::CAM_Z - p.z).max(1.);
    axes.max_element() * 1440. / (2. * depth * 19f32.to_radians().tan())
}

pub(super) fn cove(mb: &mut Mb, bed: super::floors::Bed, seed: u64) {
    use crate::scene::Reef::Moonveil;
    // Detached outcrops sit in front of longer tilted bedding planes.
    // Keep two horizon notches behind the nursery and a lower saddle
    // in front of the old arch. The central water remains navigable.
    let mut rng = Rng::new(seed ^ 0x71ea29);
    for (i, (x, z, w, h, d)) in [
        (-31., -9., 6.6f32, 6.1f32, 8.7f32),
        (-24., -13., 5.8, 7.5, 3.7),
        (-22., -5., 4.2, 5.3, 6.4),
        (-26., 3., 4.7, 9.1, 6.5),
        (-21.6, 8., 3.3, 3.9, 4.8),
        (-24., 15., 5.3, 7.6, 4.9),
        (-18.7, 19.4, 4.3, 3.6, 3.2),
        (-18., 24., 5.6, 5.6, 5.9),
        (-12.5, 28., 4.7, 3.8, 4.4),
        (-9.7, 32., 3.2, 5.8, 4.2),
        (-4.8, 31., 4., 2.9, 3.1),
        (0.4, 36., 5.6, 2., 3.5),
        (5.3, 29., 4.1, 4.8, 3.9),
        (11.6, 30., 5.6, 3.2, 3.5),
        (13.3, 24.9, 3.3, 5.7, 4.6),
        (21.1, 25., 3.2, 2.6, 2.6),
        (24.6, 19.4, 5.2, 5.9, 5.2),
        (26., 13., 5.7, 6.7, 5.2),
        (28., 8.1, 4.3, 4.6, 4.5),
        (23.7, 1.3, 4.7, 7.2, 6.2),
        (28., -6., 5.7, 2.4, 5.3),
        (22.9, -11.5, 3.2, 6.7, 4.6),
        (24.5, -17., 5.2, 7.6, 3.8),
        (-9.7, -44., 4.8, 4.1, 4.4),
        (-1.6, -48., 6.3, 2., 3.4),
        (6.2, -46.5, 2.7, 3.8, 4.4),
        (15., -43., 6.4, 3.2, 4.1),
        (-14.7, -7.3, 1.5, 2.8, 2.4),
        (-16.4, -3.1, 2.4, 1.6, 1.1),
        (-16.1, 10.1, 2., 2.6, 1.7),
        (-11.4, 15.7, 1.7, 1.8, 1.3),
        (-6.1, 22., 2.6, 2.5, 1.6),
        (4., 21.8, 1.7, 1.8, 1.9),
        (11., 18., 2.8, 3.1, 1.4),
        (17.7, 12.2, 1.9, 2.7, 3.6),
        (16.6, 4.3, 2.1, 3.9, 2.5),
        (17.4, -5.7, 2.2, 2.6, 2.5),
        (-6.9, -25., 1.4, 1.6, 1.4),
        (6.1, -28.1, 1.7, 1.3, 1.7),
        (-4.6, -33.6, 1.3, 1.7, 1.9),
        (8.9, -35.3, 1.9, 1.6, 1.5),
    ]
    .into_iter()
    .enumerate()
    {
        if z < -40. {
            continue;
        } // The former closing wall is now the strait.
        let (base, _) = bed.anchor(mb, x, z, 0.58 * w.min(d));
        let h = h.min((6.28 - base.y) * 0.73);
        let axes = Vec3::new(w, h, d);
        let id = 65061 + i as u32 * 47;
        weathered_body(
            mb,
            base + Vec3::Y * (h * 0.17),
            axes,
            Moonveil,
            id,
            if i < 27 { 4 } else { 5 },
        );
        for j in 0..5 {
            let a = TAU * j as f32 / 5. + rng.sym() * 0.48;
            let t = rng.range(0.72, 1.17);
            let s = rng.range(0.15, 0.5);
            let q = axes * Vec3::new(s, s * rng.range(0.31, 1.05), s * rng.range(0.56, 1.1));
            let (root, _) = bed.anchor(mb, x + a.cos() * t * w, z + a.sin() * t * d, q.x * 0.62);
            weathered_body(mb, root + Vec3::Y * q.y * 0.09, q, Moonveil, id + j + 1, 3);
        }
    }
    for j in 0..1070 {
        let x = rng.sym() * 24.;
        let z = rng.range(-40., 25.);
        if x.abs() < 12. && (-13.0..6.0).contains(&z) {
            continue;
        }
        let radius = rng.range(0.052, 0.39) * rng.range(0.54, 1.);
        let (root, _) = bed.anchor(mb, x, z, radius * 0.85);
        rubble(
            mb,
            root,
            Vec3::new(1., rng.range(0.26, 0.65), rng.range(0.49, 1.3)) * radius,
            j + 5801,
            if radius < 0.2 { 1 } else { 2 },
        );
    }
}

pub(super) fn weathered_body(
    mb: &mut Mb,
    c: Vec3,
    extent: Vec3,
    reef: crate::scene::Reef,
    seed: u32,
    level: u32,
) {
    use crate::scene::Reef::*;
    let (dirs, faces) = icosphere(level);
    let mut rng = Rng::new(seed as u64 * 1999 + 57);
    let phase = rng.range(0., TAU);
    let hand = if c.x < 0. { 1. } else { -1. };
    let frame = Quat::from_rotation_y(rng.sym() * 0.61)
        * Quat::from_rotation_z(match reef {
            Moonveil => 0.36 * hand + 0.095 * rng.sym(),
            Ruins => 0.29 * rng.sym(),
            _ => 0.14 * rng.sym(),
        });
    let (deep, exposed, patina, grain) = match reef {
        Lagoon => (0x544c42, 0xc4af80, 0x60895c, 0.12),
        Ember => (0x201c1c, 0x805c4b, 0xa14922, 0.10),
        Moonveil => (0x171a39, 0x575c91, 0x393064, 0.095),
        Abyss => (0x161b26, 0x545774, 0x34525a, 0.17),
        Pacific => (0x614d43, 0xc1a47d, 0x984f52, 0.16),
        Kelp => (0x1f2532, 0x636b79, 0x777538, 0.08),
        Ruins => (0x48433d, 0xb6a28b, 0x636b54, 0.075),
    };
    let shift = Vec3::new(rng.sym(), rng.sym(), rng.sym()) * 7.7;
    let mut cuts = [Vec3::ZERO; 8];
    for (i, plane) in cuts.iter_mut().enumerate() {
        let a = (i as f32 + 0.19 * rng.sym()) * TAU / 8.;
        *plane = Vec3::new(a.cos(), 0.37 * rng.sym(), a.sin()) / rng.range(0.72, 1.13);
    }
    let first = mb.verts.len() as u32;
    let points: Vec<_> = dirs
        .into_iter()
        .map(|d| {
            let q = d + shift;
            let core = fbm3(q * 1.62, 3, seed) - 0.5;
            let grit = fbm3(q * 6.4, 2, seed + 67) - 0.5;
            let skin = fbm3(q * 12.3, 2, seed + 149) - 0.5;
            let veining = d.y + 0.092 * d.z + 0.112 * core;
            let joint = 1.
                - smoothstep(
                    0.014,
                    0.105,
                    (d.x + 0.48 * d.y + 0.2 * d.z + core * 0.19).abs(),
                );
            let pore = 1. - smoothstep(0.04, 0.315, (0.55 + grit + 0.4 * skin).abs());
            let layer = 1. - smoothstep(0.036, 0.42, (veining * 10.5 + phase).sin().abs());
            let rise = 1. - smoothstep(0., 0.37, (d.y - 0.05).abs());
            let radius = joint_radius(d, &cuts);
            let topology = match reef {
                Lagoon => 1. - 0.18 * rise - 0.14 * pore - 0.088 * joint + 0.30 * core,
                Pacific => {
                    1. + 0.13 * (d.z * 5. + phase).sin() - 0.18 * pore - 0.11 * rise + 0.41 * core
                }
                Ember => {
                    radius.min(1. / d.y.abs().max(0.82)) * 0.83 + 0.14 - 0.17 * joint - 0.04 * layer
                        + 0.16 * core
                }
                Abyss => 1. - 0.21 * joint - 0.17 * pore - 0.08 * layer + 0.54 * core,
                Moonveil => 0.67 * radius + 0.31 - 0.19 * joint - 0.12 * layer + 0.21 * core,
                Kelp => 0.22 * radius + 0.77 - 0.11 * joint - 0.19 * rise + 0.31 * core,
                Ruins => 1. / d.abs().max_element().max(0.81) - 0.14 * joint + 0.16 * core,
            };
            let mut l = d * (topology + grain * grit + 0.044 * skin);
            l.y = match reef {
                Lagoon | Pacific => l.y + 0.054 * grit,
                Ember | Ruins => l.y * 0.49 + 0.43 * (l.y * 2.1).tanh() + 0.09 * d.x,
                Kelp => l.y + 0.11 * d.x - 0.14 * rise,
                Moonveil => l.y * 0.56 + 0.26 * (l.y * 3.1).tanh() - 0.067 * layer,
                Abyss => l.y + 0.16 * d.x + 0.16 * core,
            };
            l.x += match reef {
                Kelp => 0.26 * d.y,
                Moonveil => 0.17 * d.y,
                Abyss => 0.085 * d.y,
                _ => 0.,
            };
            let p = c + frame * (l * extent);
            let high = 0.5 + 0.5 * d.y;
            let lift = (0.16 + high * 0.57 + 0.31 * core + 0.34 * skin).clamp(0., 1.);
            let bloom = smoothstep(0.29, 0.64, 0.49 * high + 0.69 * core + grit + 0.16 * skin);
            let shade = mix3(
                mix3(hex(deep), hex(exposed), lift),
                hex(patina),
                bloom * 0.57,
            );
            let ao = (1. - 0.39 * joint - 0.24 * layer - 0.42 * pore).max(0.32);
            mb.v(
                p,
                Vec3::Y,
                mul3(shade, ao * (0.92 + grit * 0.36)),
                ROCK,
                [0.; 4],
            );
            p
        })
        .collect();
    for (i, n) in smooth_normals(&points, &faces, c).into_iter().enumerate() {
        mb.verts[first as usize + i].nrm = n.to_array();
    }
    for [a, b, c] in faces {
        mb.tri(first + a, first + b, first + c);
    }
}
pub(super) fn formation(mb: &mut Mb, reef: crate::scene::Reef, c: Vec3, r: Vec3, seed: u32) {
    let span = contour_radius(c, r);
    weathered_body(mb, c, r, reef, seed, if span > 286. { 5 } else { 4 });
    let mut rng = Rng::new(seed as u64 * 9241 + 67);
    let reach = if r.x > 1.5 { 5 } else { 3 };
    for i in 0..reach {
        let a = (i as f32 + 0.4 + rng.sym() * 0.27) / reach as f32 * PI;
        let scale = if i < 2 {
            rng.range(0.32, 0.62)
        } else {
            rng.range(0.11, 0.34)
        };
        let axes = r * Vec3::new(1.11, rng.range(0.65, 1.12), 0.9) * scale;
        let pitch = 0.79 + rng.range(0., 0.52) * (1. - scale);
        let mut p = c + Vec3::new(a.cos(), 0., a.sin()) * r * pitch;
        p.y = super::floors::profile(reef, p.x, p.z, floor_height(p.x, p.z)) + axes.y * 0.14;
        let span = contour_radius(p, axes);
        weathered_body(
            mb,
            p,
            axes,
            reef,
            seed + 393 * i as u32 + 13,
            if span > 134. {
                4
            } else if span > 42. {
                3
            } else {
                2
            },
        );
    }
}
