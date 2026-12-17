//! Matched patches carry two residents on opposite sides of a split cockle.
//! Their independent leg and claw rigging shares a seeded encounter clock.
use super::*;
use crate::island::Camera;

#[derive(Clone, Copy)]
pub(super) struct Diner {
    pub p: Vec3,
    pub frame: Mat3,
    pub scale: f32,
    pub id: usize,
}

impl Diner {
    fn center(self) -> Vec3 {
        self.p + self.frame.y_axis * (self.scale * 0.36)
    }
    fn radius(self) -> f32 {
        guard(self.id) * self.scale
    }
    pub fn reach(self) -> f32 {
        self.radius() + 0.36 * self.scale
    }
    fn guard(self) -> (Vec3, f32) {
        (self.center(), self.radius())
    }
    fn lobster(self) -> bool {
        matches!(self.id, 0 | 4 | 6)
    }
    fn forward_span(self) -> f32 {
        if self.lobster() {
            1.61
        } else {
            1.17
        }
    }
    // x stretches 0.66 shell units either way. Both diners arrive with
    // their inner claws over the cockle but their antennae clear of each other.
    fn opposite(self) -> Vec3 {
        self.p + self.frame * v(1.94, 0., self.forward_span() * 2.) * self.scale
    }
    // Search opposite sides of the reef before retrying at a juvenile
    // scale. No relaxation of the swept footprint on rough or sloped rock.
    pub fn neighbours(
        self,
        margin: Vec3,
        free: impl Fn(Vec3, f32) -> bool,
        homes: &[(Vec3, f32)],
    ) -> Option<(Self, Self)> {
        let dir = self.frame.z_axis;
        let side = self.frame.x_axis;
        for scale in [self.scale, (self.scale * 0.73).max(0.249)] {
            if scale > self.scale {
                continue;
            }
            for angle in [
                0f32,
                PI,
                PI * 0.5,
                -PI * 0.5,
                PI * 0.25,
                -PI * 0.25,
                PI * 0.75,
                -PI * 0.75,
            ] {
                let frame = if angle == 0. && scale == self.scale {
                    self.frame
                } else {
                    let heading = dir * angle.cos() + side * angle.sin();
                    let Some(frame) = support(self.p, self.frame.y_axis, heading, scale) else {
                        continue;
                    };
                    frame
                };
                let host = Self {
                    frame,
                    scale,
                    ..self
                };
                if !free(host.center(), host.radius()) {
                    continue;
                }
                if let Some(other) = host.partner(margin, &free, homes) {
                    return Some((host, other));
                }
            }
        }
        None
    }
    fn partner(
        self,
        margin: Vec3,
        free: impl Fn(Vec3, f32) -> bool,
        homes: &[(Vec3, f32)],
    ) -> Option<Self> {
        let dest = self.opposite();
        let r = self.reach();
        if (dest - margin - Vec3::splat(32.))
            .with_y(0.)
            .abs()
            .max_element()
            > 32. - r
        {
            return None;
        }
        let (p, n) = terrain::bed_contact(dest.x, dest.z);
        if n.y < 0.71
            || p.y > -0.89
            || p.y < -121.
            || (p.y - dest.y).abs() > 0.095 * self.scale
            || homes
                .iter()
                .any(|&(q, d)| p.distance_squared(q) < (d + r + 0.09).powi(2))
        {
            return None;
        }
        let frame = support(p, n, -self.frame.z_axis, self.scale)?;
        if frame.z_axis.dot(self.frame.z_axis) > -0.997
            || frame.x_axis.dot(self.frame.x_axis) > -0.994
        {
            return None;
        }
        let peer = Self { p, frame, ..self };
        if !free(peer.center(), self.radius()) || ember::sample(world::active().seed, p).lava > 0.59
        {
            return None;
        }
        let mid = self.p.lerp(p, 0.5);
        let (q, up) = terrain::bed_contact(mid.x, mid.z);
        if (q.y - mid.y).abs() > 0.051 * self.scale
            || up.dot(self.frame.y_axis) < 0.96
            || !free(q, self.scale * 0.43)
        {
            return None;
        }
        Some(peer)
    }
    pub fn draw(
        self,
        m: &mut Mesh,
        occupancy: &mut clearance::Tile,
        role: u32,
        clock: u32,
        tint: Vec3,
    ) {
        let Self {
            p,
            frame,
            scale,
            id,
        } = self;
        let individual = world::key(
            world::active().seed,
            0x43524142,
            (16. * p.x).round() as i32,
            (16. * p.z).round() as i32,
            0,
        );
        let start = m.vtx.len();
        animal(m, id, individual);
        let motion = resident_motion(p, frame.x_axis, scale, role, clock, id);
        for pt in &mut m.vtx[start..] {
            pt.p = (p + frame * Vec3::from(pt.p) * scale).into();
            pt.n = (frame * Vec3::from(pt.n)).into();
            pt.col = (Vec3::from(pt.col) * tint).into();
            pt.motion = motion;
        }
        crate::island::salvage::crab(m, p, frame, scale, id, start);
        occupancy.fauna.push((p, frame.z_axis, scale, id));
    }
}

// 16-bit position plus 8-bit tangent per component, all exactly
// representable in an f32. No per-vertex time sampling or drift at seams.
fn encode(p: Vec3, axis: Vec3, scale: f32, role: u32, clock: u32) -> [f32; 4] {
    let cells = ((p + Vec3::splat(1024.)) * 32.).round();
    let xyz = cells * 256. + (axis * 127.).round() + Vec3::splat(127.);
    let w = ((clock * 8 + role) * 1024) as f32 + (scale * 1024.).floor();
    xyz.extend(w).to_array()
}

// The encounter clock, role and scale use 21 bits. The remaining three
// exactly representable bits select this resident's walk and shell pattern.
fn resident_motion(
    p: Vec3,
    axis: Vec3,
    scale: f32,
    role: u32,
    clock: u32,
    species: usize,
) -> [f32; 4] {
    debug_assert!(species < 7 && scale < 1. && role < 8 && clock < 256);
    let mut motion = encode(p, axis, scale, role, clock);
    motion[3] += (species << 21) as f32;
    motion
}

fn clock_at(p: Vec3) -> (u32, u32) {
    let h = world::key(
        world::active().seed,
        0x6d757373656c,
        (p.x * 32.).round() as i32,
        (p.z * 32.).round() as i32,
        0,
    );
    ((h % 3) as u32, ((h >> 16) & 255) as u32)
}

pub(super) fn pair(
    m: &mut Mesh,
    occupied: &mut clearance::Tile,
    host: Diner,
    guest: Diner,
    tint: Vec3,
    trace: bool,
) {
    let mid = host.p.lerp(guest.p, 0.5);
    let (story, clock) = clock_at(mid);
    host.draw(m, occupied, story * 2 + 1, clock, tint);
    guest.draw(m, occupied, story * 2 + 2, clock, v(1.14, 1.09, 1.12));
    let (p, n) = terrain::bed_contact(mid.x, mid.z);
    cockle(m, p, n, host.frame.z_axis, host.scale);
    morsel(m, p, n, host, story * 2 + 1, clock);
    morsel(m, p, n, guest, story * 2 + 2, clock);
    // Fish and later tide-pool residents avoid the feeding run. Divers can swim through.
    occupied.add_soft_blocks(&[host.guard(), guest.guard(), (p, host.scale * 0.43)]);
    if trace {
        eprintln!(
            "Benthic pair {} {mid:?} scale {} story {story} phase {} period {}",
            host.id,
            host.scale,
            clock as f32 / 256.,
            15.5 + clock as f32 / 256. * 9.
        );
    }
}

// Draw the elastic piece of mantle at full reach. The leading end follows
// a closing pincer, while the other remains attached to the cockle.
fn morsel(m: &mut Mesh, p: Vec3, up: Vec3, owner: Diner, role: u32, clock: u32) {
    let start = m.vtx.len();
    let axis = owner.frame.x_axis;
    let (x, z) = match owner.id {
        0 => (0.342, 0.936),
        4 => (0.366, 0.872),
        6 => (0.322, 1.013),
        2 => (0.371, 0.947),
        3 => (0.452, 1.009),
        _ => (0.48, 0.94),
    };
    let root = p + (up * 0.11 - owner.frame.z_axis * 0.094) * owner.scale;
    let tip = owner.p + owner.frame * v(x + 0.55, 0.297, z) * owner.scale;
    let motion = encode(root, axis, owner.scale, role, clock);
    pipe(m, 7, WALKER, 8, |t| {
        let bulge = (t * PI).sin();
        let q = root.lerp(tip, t) + up * owner.scale * 0.074 * bulge;
        let pigment = rgb(0xff9e28).lerp(rgb(0xffda90), t);
        (
            q,
            owner.scale * (0.035 + 0.010 * bulge - 0.013 * t),
            pigment,
            8. + t * 0.98,
        )
    });
    for v in &mut m.vtx[start..] {
        v.motion = motion;
    }
    crate::island::salvage::morsel(m, owner.p, start);
}

fn cockle(m: &mut Mesh, p: Vec3, n: Vec3, f: Vec3, scale: f32) {
    let side = n.cross(f).normalize();
    let fore = side.cross(n);
    // Two fluted, broken valves, each with its own nacreous inside.
    for sign in [-1., 1.] {
        for inner in [false, true] {
            let start = m.vtx.len() as u32;
            for row in 0..=7u32 {
                let r = row as f32 / 7.;
                for col in 0..=26u32 {
                    let a = (col as f32 / 26. - 0.5) * 2.59;
                    let ridge = (a * 31.5).cos();
                    let x = sign * (0.041 + 0.255 * r * a.cos());
                    let z = 0.207 * r * a.sin();
                    let y = (0.067 - 0.047 * (r * PI).sin() + 0.084 * r * r + 0.013 * r * ridge)
                        + if inner { 0.017 } else { 0. };
                    let d = side * x + fore * z;
                    let nor = (n - d * (r * 2.8)).normalize() * if inner { 1. } else { -1. };
                    let color =
                        if inner { rgb(0xffe3b7) } else { rgb(0x9b5266) } * (0.83 + 0.14 * ridge);
                    let k = m.v(p + (d + n * y) * scale, nor, color, SHELL, 0.83);
                    if row > 0 && col > 0 {
                        if (sign > 0.) == inner {
                            m.quad(k - 28, k - 27, k, k - 1)
                        } else {
                            m.quad(k - 28, k - 1, k, k - 27)
                        }
                    }
                }
            }
            debug_assert_eq!(m.vtx.len() as u32 - start, 8 * 27);
        }
    }
    let root = p + n * scale * 0.052;
    let mut prev = 0;
    for j in 0..=6 {
        let t = (j as f32 / 6. - 0.5) * PI;
        let row = m.vtx.len() as u32;
        for k in 0..12u32 {
            let a = TAU * k as f32 / 12.;
            let d = (side * a.cos() + fore * a.sin()) * t.cos() + n * t.sin();
            let q = side * (0.085 * d.dot(side))
                + fore * (0.228 * d.dot(fore))
                + n * (0.104 * d.dot(n));
            let index = m.v(
                root + q * scale,
                d,
                rgb(0xff8e35) * (0.9 + 0.25 * t.sin()),
                SHELL,
                0.85,
            );
            if j > 0 {
                m.quad(prev + k, prev + (k + 1) % 12, row + (k + 1) % 12, index);
            }
        }
        prev = row;
    }
}

fn title(id: usize, story: u32) -> &'static str {
    if matches!(id, 0 | 4 | 6) {
        [
            "Two lobsters contest a split cockle",
            "Lobsters feeding together",
            "Lobsters taking turns on watch",
        ][story as usize]
    } else {
        [
            "Two crabs contest a split cockle",
            "Crabs feeding together",
            "Crabs taking turns on watch",
        ][story as usize]
    }
}

// Paired diners are emitted consecutively on a tile. Derive their camera
// on demand without consuming an atlas slot or recording a planted pose.
pub(in crate::island) fn encounter(
    mut cam: Camera,
    seen: &[Vec3],
) -> Option<(Camera, Vec3, &'static str)> {
    let residents = clearance::animals();
    let mut sites = Vec::new();
    for entries in residents.windows(2) {
        let [(p, a, scale, id), (q, b, t, other)] = [entries[0], entries[1]];
        if id != other
            || scale != t
            || a.dot(b) > -0.997
            || p.distance_squared(q) > (4.05 * scale).powi(2)
        {
            continue;
        }
        let mid = p.lerp(q, 0.5);
        if seen.contains(&mid) {
            continue;
        }
        let d = mid.distance(cam.eye);
        sites.push((d + 1.2 / scale, mid, p, q, a, scale, id));
    }
    sites.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.x.total_cmp(&b.1.x))
            .then_with(|| a.1.z.total_cmp(&b.1.z))
    });
    for (_, mid, p, q, f, scale, id) in sites {
        let up = terrain::bed_contact(mid.x, mid.z).1;
        let side = up.cross(f).normalize_or_zero();
        let aim = mid + up * (0.35 * scale);
        let size = if matches!(id, 0 | 4 | 6) { 1.13 } else { 1. };
        for (lateral, height, along) in [
            (3.62, 2.73, -1.20),
            (-3.62, 2.73, 1.20),
            (3.40, 3.8, -0.17),
            (-3.40, 3.8, 0.17),
            (2.5, 4.4, 0.42),
            (-2.5, 4.4, -0.42),
            (2.65, 2.5, -1.37),
            (-2.65, 2.5, 1.37),
        ] {
            let eye = mid + (side * lateral + up * height + f * along) * scale * size;
            if eye.y > -0.46 || !terrain::sphere_clear(eye, 0.2) {
                continue;
            }
            cam.look(eye, aim);
            cam.fov = 54.;
            if !world::can_swim(cam, &[]) {
                continue;
            }
            if [p, q, mid].into_iter().any(|r| {
                let dest = r + up * (scale * 0.23);
                (1..11).any(|k| {
                    let v = eye.lerp(dest, k as f32 / 11.);
                    !clearance::swimmable(v, 0.06) || !terrain::sphere_clear(v, 0.04)
                })
            }) {
                continue;
            }
            let (story, clock) = clock_at(mid);
            let label = title(id, story);
            if std::env::var_os("MOONVEIL_BENTHOS").is_some() {
                let phase = clock as f32 / 256.;
                let period = 15.5 + phase * 9.;
                let time = (0.39 - phase).rem_euclid(1.) * period;
                eprintln!(
                    "Encounter camera {eye:?} {aim:?} {} {time} {label}, repeats every {period}s",
                    cam.fov
                );
            }
            return Some((cam, mid, label));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crab_rig_survives_tile_boundaries() {
        for root in [v(999., -122., -991.333), v(-999., 0.8, 999.), v(0., 0., 0.)] {
            for slot in 0..7 {
                let tangent = v(0.9, -0.3, 0.27).normalize();
                let rig = encode(root, tangent, 0.719, slot, 255);
                let data = v(rig[0], rig[1], rig[2]);
                let cells = (data / 256.).floor();
                assert!((cells / 32. - Vec3::splat(1024.)).distance(root) < 0.028);
                let dir = (data - cells * 256. - Vec3::splat(127.)).normalize();
                assert!(dir.dot(tangent) > 0.9999);
                assert_eq!((rig[3] / 1024.).floor() as u32, 255 * 8 + slot);
                assert!(((rig[3] / 1024.).fract() - 0.719).abs() < 0.001);
                for species in 0..7 {
                    let packed = resident_motion(root, tangent, 0.719, slot, 255, species);
                    let high = (packed[3] / 2097152.).floor();
                    assert_eq!(high as usize, species);
                    assert_eq!(packed[3] - high * 2097152., rig[3]);
                }
            }
        }
    }
    #[test]
    fn both_sides_of_a_meal_are_covered_even_at_full_extension() {
        for id in 0..7 {
            let diner = Diner {
                p: v(-572., -38., 337.),
                frame: Mat3::from_rotation_z(-0.41) * Mat3::from_rotation_y(1.17),
                scale: 0.37,
                id,
            };
            let p = diner.p.lerp(diner.opposite(), 0.5);
            let mut mesh = Mesh::default();
            cockle(
                &mut mesh,
                p,
                diner.frame.y_axis,
                diner.frame.z_axis,
                diner.scale,
            );
            for vertex in &mesh.vtx {
                assert!(Vec3::from(vertex.p).distance(p) < 0.43 * diner.scale);
            }
            let split = mesh.vtx.len();
            morsel(&mut mesh, p, diner.frame.y_axis, diner, 5, 117);
            for vertex in &mesh.vtx[split..] {
                let w = vertex.aux.fract();
                assert_eq!(vertex.aux.floor(), 8.);
                let distance = Vec3::from(vertex.p).distance(diner.center());
                assert!(distance + w * diner.scale * 0.35 < diner.radius());
            }
            assert!(mesh.idx.iter().all(|&i| (i as usize) < mesh.vtx.len()));
        }
    }
    #[test]
    fn no_claw_or_feeler_crosses_the_opposites_half() {
        for id in 0..7 {
            let diner = Diner {
                p: Vec3::ZERO,
                frame: Mat3::IDENTITY,
                scale: 1.,
                id,
            };
            let mut mesh = Mesh::default();
            animal(&mut mesh, id, 4);
            for pt in &mesh.vtx {
                let z = pt.p[2];
                let height = pt.p[1].abs();
                // Account for the permitted 0.997 dot-product tilt, a
                // quantized travel axis, vertical claw lift and terrain fit.
                assert!(
                    z + 0.078 * (height + 0.17) + 0.031 < diner.forward_span(),
                    "id={id} z={z} height={height}"
                );
            }
        }
    }
}
