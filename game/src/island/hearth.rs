//! Cook fires and open stone forges. The immutable hearth shapes are shared
//! between settlements. Only the closest eight heat sources need volume
//! integration. Further hearths retain their beds of incandescent coals.
use super::{vec3, Camera, Mesh, Vec3, Vertex};
use std::{cell::Cell, f32::consts::TAU, sync::LazyLock};

const STONE: f32 = 105.;
const IRON: f32 = 106.;
const BARK: f32 = 107.;
const CUT: f32 = 108.;
const COAL: f32 = 109.;
const SPARK: f32 = 110.;
const STATIONS: usize = 8;
type Lamps = [[f32; 4]; STATIONS];
thread_local! { static LAMPS: Cell<Lamps> = const { Cell::new([[0.;4];STATIONS]) }; }

// Filled immediately before Render::draw on the owning render thread.
// World generation workers never see the player's lights.
pub(super) fn lights() -> Lamps {
    LAMPS.with(Cell::get)
}

fn radial(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
fn noise(k: f32) -> f32 {
    (0.5 + (k * 23.71 + 0.63).sin() * 1843.73).rem_euclid(1.)
}
const Y: Vec3 = Vec3::Y;
const IRON_COLOR: Vec3 = vec3(0.29, 0.245, 0.223);
const BRONZE: Vec3 = vec3(0.65, 0.39, 0.18);
const ROCK_COLOR: Vec3 = vec3(0.456, 0.422, 0.376);

// Re-use topology, not the draw buffer. The same model can have different
// facings and fire phases. Only the little rising sparks vary every frame.
struct Model {
    v: Vec<Vertex>,
    i: Vec<u32>,
}
impl Model {
    fn new(forge: bool, detailed: bool) -> Self {
        let mut m = Mesh::default();
        if forge {
            kiln(&mut m, detailed)
        } else {
            pit(&mut m, detailed)
        }
        Self { v: m.vtx, i: m.idx }
    }
    fn add(&self, m: &mut Mesh, root: Vec3, azimuth: f32) {
        let start = m.vtx.len() as u32;
        let (s, c) = azimuth.sin_cos();
        let turn = |[x, y, z]: [f32; 3]| vec3(x * c - z * s, y, z * c + x * s);
        m.vtx.extend(self.v.iter().map(|v| Vertex {
            p: (root + turn(v.p)).to_array(),
            n: turn(v.n).to_array(),
            ..*v
        }));
        m.idx.extend(self.i.iter().map(|i| i + start))
    }
}
static SHAPES: LazyLock<[Model; 4]> =
    LazyLock::new(|| std::array::from_fn(|i| Model::new(i % 2 == 1, i < 2)));

fn vertex(m: &mut Mesh, p: Vec3, n: Vec3, pigment: Vec3, mat: f32, aux: f32, uvw: Vec3) {
    m.v(p, n, pigment, mat, aux);
    m.motion(uvw.extend(0.).to_array());
}

// Local u runs across the bark. Keep a second seam vertex so that a ring
// interpolates around the diameter consistently. Faces on the cut ends use
// radial coordinates, not a stretched copy of the bark texture.
fn rod(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, sides: u32, color: Vec3, mat: f32) {
    let d = (b - a).normalize();
    let u = d.any_orthonormal_vector();
    let v = d.cross(u);
    let axis = |j: u32| {
        let theta = TAU * j as f32 / sides as f32;
        u * theta.cos() + v * theta.sin()
    };
    let first = m.vtx.len() as u32;
    for j in 0..=sides {
        let s = j as f32 / sides as f32;
        let n = axis(j);
        let bark = if mat == BARK {
            1. + 0.067 * (s * TAU * 3.).sin() + 0.045 * (s * TAU * 5.).cos()
        } else {
            1.
        };
        for (q, t) in [(a, 0.), (b, 1.)] {
            let offset = n * r * bark;
            vertex(m, q + offset, n, color, mat, 0.89, vec3(s, t, 0.));
        }
        if j > 0 {
            let i = first + 2 * j;
            m.quad(i - 2, i, i + 1, i - 1)
        }
    }
    for (sign, centre) in [(-1., a), (1., b)] {
        let face = m.vtx.len() as u32;
        let tag = if mat == BARK { CUT } else { mat };
        let dye = if mat == BARK {
            vec3(0.62, 0.38, 0.215)
        } else {
            color
        };
        vertex(m, centre, d * sign, dye, tag, 1., Vec3::ZERO);
        for j in 0..=sides {
            let n = axis(j);
            let s = j as f32 / sides as f32;
            let rough = if mat == BARK {
                1. + 0.067 * (s * TAU * 3.).sin() + 0.045 * (s * TAU * 5.).cos()
            } else {
                1.
            };
            vertex(
                m,
                centre + n * r * rough,
                d * sign,
                dye,
                tag,
                1.,
                vec3(n.dot(u), n.dot(v), 0.),
            );
            if j > 0 {
                if sign > 0. {
                    m.tri(face, face + j, face + j + 1)
                } else {
                    m.tri(face, face + j + 1, face + j)
                }
            }
        }
    }
}

// Striated fieldstones and coal fragments. Distort the rings of a flattened
// superellipsoid, then blend its plane normals around the broken corners.
fn chunk(
    m: &mut Mesh,
    at: Vec3,
    r: Vec3,
    angle: f32,
    mat: f32,
    color: Vec3,
    seed: f32,
    fine: bool,
) {
    let sides = if fine { 10 } else { 6 };
    let rows = if fine { 6 } else { 4 };
    let u = radial(angle);
    let v = Y.cross(u);
    let rounded = |x: f32| x.signum() * x.abs().powf(0.76);
    let first = m.vtx.len() as u32;
    let base = |h: f32| at + (Y + u * 0.112 * seed) * r.y * h;
    let bottom = base(-1.);
    let top = base(1.);
    vertex(m, bottom, -Y, color, mat, 0.58, Vec3::ZERO);
    vertex(m, top, Y, color, mat, 1., Vec3::ZERO);
    let index = |j: u32, k: u32| first + 2 + (j - 1) * sides + k % sides;
    for j in 1..rows {
        let a = (j as f32 / rows as f32 - 0.5) * 0.5 * TAU;
        let h = rounded(a.sin());
        let width = rounded(a.cos());
        for k in 0..sides {
            let b = TAU * k as f32 / sides as f32 + seed * 0.65 + 0.093 * h;
            let x = rounded(b.cos()) * width;
            let z = rounded(b.sin()) * width;
            let split = (noise(k as f32 + 21. * seed + j as f32 * 0.2) - 0.5) * 0.227;
            let q = base(h)
                + u * x * r.x * (1. + split)
                + v * z * r.z * (1. - split * 0.55)
                + Y * r.y * split * 0.39;
            let n = (u * (x * x.abs() / r.x) + v * (z * z.abs() / r.z) + Y * (h * h.abs() / r.y))
                .normalize();
            vertex(
                m,
                q,
                n,
                color * (0.98 + split),
                mat,
                0.81 + 0.17 * h,
                Vec3::ZERO,
            );
        }
        for k in 0..sides {
            let i = index(j, k);
            let next = index(j, k + 1);
            if j == 1 {
                m.tri(first, next, i)
            } else {
                m.quad(i - sides, next - sides, next, i)
            }
            if j == rows - 1 {
                m.tri(first + 1, i, next)
            }
        }
    }
}

// Masonry voussoirs, iron hoops and the forge rim share the same radial
// profile. Separate normals keep the iron bands crisp against rough brick.
fn arc(
    m: &mut Mesh,
    lo: f32,
    hi: f32,
    inner: f32,
    outer: f32,
    a: f32,
    b: f32,
    sides: u32,
    dye: Vec3,
    material: f32,
) {
    let first = m.vtx.len() as u32;
    for k in 0..=sides {
        let t = k as f32 / sides as f32;
        let d = radial(a + (b - a) * t);
        let chamfer = 0.012_f32.min((hi - lo) * 0.25).min((outer - inner) * 0.25);
        let normal = (Y + d).normalize();
        for (radius, y, n) in [
            (inner, lo, -d),
            (outer - chamfer, lo, d - Y),
            (outer, lo + chamfer, d),
            (outer, hi - chamfer, d),
            (outer - chamfer, hi, normal),
            (inner, hi, Y),
            (inner, hi, -d),
        ] {
            vertex(
                m,
                d * radius + Y * y,
                n.normalize(),
                dye,
                material,
                0.9,
                Vec3::ZERO,
            );
        }
        if k > 0 {
            let i = first + 7 * k;
            for (l, r) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (6, 0)] {
                m.quad(i - 7 + l, i - 7 + r, i + r, i + l)
            }
        }
    }
    if b - a < TAU - 0.002 {
        for (k, d) in [(0, radial(a)), (sides, radial(b))] {
            let dir = if k == 0 { 1. } else { -1. };
            let n = Y.cross(d) * dir;
            let i = m.vtx.len() as u32;
            for (radius, y) in [(inner, lo), (outer, lo), (outer, hi), (inner, hi)] {
                vertex(m, d * radius + Y * y, n, dye, material, 0.83, Vec3::ZERO)
            }
            if k == 0 {
                m.quad(i, i + 3, i + 2, i + 1)
            } else {
                m.quad(i, i + 1, i + 2, i + 3)
            }
        }
    }
}

fn embers(m: &mut Mesh, height: f32, detailed: bool, forge: bool) {
    let scale = if forge { 0.86 } else { 1. };
    let base = Y * height;
    let charcoal = vec3(0.14, 0.11, 0.095);
    rod(m, base - Y * 0.08, base, 0.53 * scale, 20, charcoal, STONE);
    for i in 0..if detailed { 39 } else { 15 } {
        let seed = i as f32;
        let a = seed * 2.39996;
        let distance = (seed / if detailed { 39. } else { 15. }).sqrt() * scale;
        let origin = base + radial(a) * distance * 0.49 + Y * (0.068 - 0.057 * distance);
        let r = vec3(0.098, 0.075, 0.073) * (0.75 + noise(seed + 0.38) * 0.6);
        let ink = vec3(1., 0.15, 0.01) * (0.41 + noise(seed + 0.2) * 0.53);
        chunk(m, origin, r, a * 0.42, COAL, ink, noise(seed + 0.1), false)
    }
}

fn pit(m: &mut Mesh, detailed: bool) {
    // Scorched earth below the fuel, smaller chips wedged in gaps.
    rod(
        m,
        -Y * 0.13,
        Y * 0.016,
        0.655,
        21,
        vec3(0.18, 0.145, 0.122),
        STONE,
    );
    let phase = 0.136;
    for i in 0..13 {
        let k = i as f32;
        let a = (k + 0.042 * (k * 53.).sin()) * TAU / 13. + phase;
        let t = noise(k + 1.4);
        let stone = ROCK_COLOR
            * vec3(0.87 + t * 0.19, 0.87 + t * 0.21, 0.97 + t * 0.21)
            * (0.75 + 0.45 * noise(k + 9.8));
        let at = radial(a) * (0.668 + 0.033 * t) + Y * (0.067 + 0.042 * t);
        let r = vec3(0.15 + 0.02 * t, 0.141 + t * 0.041, 0.178 + 0.019 * t);
        chunk(m, at, r, a + 0.026 * t, STONE, stone, t, detailed);
        if detailed {
            let chip = radial(a + 0.225) * 0.73 + Y * 0.042;
            chunk(
                m,
                chip,
                vec3(0.085, 0.081, 0.071),
                a,
                STONE,
                stone * 0.81,
                1. - t,
                false,
            );
        }
    }
    embers(m, 0.048, detailed, false);
    for (i, (q, y, dy, r)) in [
        (0.24, 0.152, 0.057, 0.103),
        (-0.21, 0.17, -0.036, 0.112),
        (0.08, 0.362, 0.073, 0.098),
    ]
    .into_iter()
    .enumerate()
    {
        let dir = radial(if i == 2 { 1.15 } else { 0.21 });
        let pivot = dir.cross(Y) * q + Y * y;
        let half = dir * (0.455 + noise(i as f32) * 0.085) + Y * dy;
        rod(
            m,
            pivot - half,
            pivot + half,
            r,
            if detailed { 13 } else { 9 },
            vec3(0.40, 0.247, 0.135),
            BARK,
        );
        if detailed {
            let branch = pivot + half * 0.67;
            rod(
                m,
                branch,
                branch + half * 0.13 + Y * (r + 0.062),
                0.036,
                7,
                vec3(0.32, 0.21, 0.115),
                BARK,
            )
        }
    }
}

fn kiln(m: &mut Mesh, detailed: bool) {
    // Dry-stacked basalt plinth, bracketed bronze lip and a recessed firebox.
    // The lower opening faces +Z. Nothing spans the bed of live coals.
    let side = if detailed { 3 } else { 1 };
    let n = if detailed { 32 } else { 18 };
    let stone = vec3(0.395, 0.39, 0.397);
    let black = vec3(0.115, 0.108, 0.113);
    rod(m, -Y * 0.115, Y * 0.10, 0.88, n, stone, STONE);
    rod(m, Y * 0.076, Y * 0.785, 0.587, n, black, STONE);
    for course in 0..4 {
        let row = course as f32;
        let count = if course == 3 { 13 } else { 14 };
        let offset = if course % 2 == 1 { 0.46 } else { 0. };
        let step = TAU / count as f32;
        let lo = 0.096 + row * 0.179;
        for j in 0..count {
            let a = (j as f32 + offset) * step;
            if course < 2 && radial(a + step * 0.5).z > 0.922 {
                continue;
            }
            let seed = noise(3.67 * row + j as f32);
            let radius = 0.828 - 0.043 * row + 0.039 * seed;
            let dye = stone * (0.76 + 0.39 * seed);
            arc(
                m,
                lo,
                lo + 0.174,
                0.555,
                radius,
                a + 0.006,
                a + step - 0.006,
                side,
                dye,
                STONE,
            );
        }
    }
    for (height, radius) in [(0.474, 0.803), (0.793, 0.777)] {
        arc(
            m,
            height,
            height + 0.064,
            radius - 0.12,
            radius,
            0.,
            TAU,
            n,
            IRON_COLOR,
            IRON,
        );
        arc(
            m,
            height + 0.036,
            height + 0.05,
            radius - 0.011,
            radius + 0.004,
            0.,
            TAU,
            n,
            BRONZE,
            IRON,
        );
        if detailed {
            for j in 0..12 {
                let a = TAU * (j as f32 + 0.27) / 12.;
                let p = radial(a) * radius + Y * (height + 0.026);
                rod(
                    m,
                    p - radial(a) * 0.03,
                    p + radial(a) * 0.012,
                    0.022,
                    6,
                    BRONZE,
                    IRON,
                );
            }
        }
    }
    for j in -2..=2 {
        let q = vec3(j as f32 * 0.111, 0., 0.807);
        rod(m, q + Y * 0.095, q + Y * 0.512, 0.018, 7, IRON_COLOR, IRON)
    }
    for j in -2..=2 {
        let q = vec3(j as f32 * 0.115, 0.158, 0.657);
        chunk(
            m,
            q,
            vec3(0.082, 0.08, 0.084),
            j as f32,
            COAL,
            vec3(0.86, 0.09, 0.01),
            0.17,
            false,
        )
    }
    rod(m, Y * 0.767, Y * 0.86, 0.61, n, IRON_COLOR, IRON);
    arc(m, 0.845, 0.953, 0.515, 0.704, 0., TAU, n, IRON_COLOR, IRON);
    for j in 0..10 {
        let a = j as f32 * TAU * 0.1;
        arc(
            m,
            0.95,
            1.032,
            0.512,
            0.682,
            a + 0.006,
            a + TAU * 0.1 - 0.006,
            side,
            stone * 1.29,
            STONE,
        );
    }
    // A bank of firebrick keeps the wind out of the back of the bowl.
    for j in 0..6 {
        let a = 3.54 + j as f32 * 0.394;
        arc(
            m,
            1.026,
            1.18 + 0.26 * (1. - ((j as f32 - 2.5) / 2.5).powi(2)),
            0.521,
            0.695,
            a,
            a + 0.386,
            side,
            vec3(0.465, 0.271, 0.184) * (0.78 + 0.36 * noise(a)),
            STONE,
        );
    }
    embers(m, 0.891, detailed, true);
    for sign in [-1., 1.] {
        let q = vec3(0.895 * sign, 0., -0.07);
        // Air inlet, collar and flared bronze rim.
        for (a, b, radius, dye) in [
            (0.13, 0.37, 0.126, IRON_COLOR),
            (0.341, 0.463, 0.158, BRONZE),
            (0.455, 0.478, 0.115, black),
        ] {
            rod(
                m,
                q * 0.71 + Y * a,
                q * 0.97 + Y * b,
                radius,
                n / 2,
                dye,
                IRON,
            )
        }
    }
}

fn sparks(m: &mut Mesh, cam: Camera, p: Vec3, seed: f32, forge: bool) {
    let wind = cam.sky.uniform()[0];
    let flow = vec3(wind[0], 0., wind[1]) * (0.16 + wind[2] * 0.49);
    let eye = cam.eye - p;
    let right = eye.cross(Y).normalize_or(Vec3::X);
    let t = cam.t + seed * 19.;
    for i in 0..if forge { 27 } else { 19 } {
        let a = i as f32 * 2.39996 + seed;
        let phase = noise(a);
        let life = (t * (0.46 + phase * 0.71) + noise(a + 1.)).rem_euclid(1.);
        let amplitude = (life * TAU * 0.5).sin();
        let cutoff = 1. - (life * life);
        let radius = (0.002 + phase * 0.005) * amplitude;
        let peak = 0.62 + 1.67 * noise(a * 0.71);
        let h = peak * life * (1.45 - 0.45 * life);
        let drift = flow * h * life * 0.83;
        let at = p
            + Y * (0.083 + h)
            + radial(a) * 0.19
            + drift
            + radial(a + t * 2.15 + phase) * 0.14 * amplitude;
        let along = (Y + drift * 1.1) * (radius * (2.6 + phase));
        let across = right * radius;
        let first = m.vtx.len() as u32;
        for q in [at - along, at - across, at + along, at + across] {
            m.v(
                q,
                Y,
                vec3(4.4, 1.03 * cutoff + 0.11, 0.043) * amplitude,
                SPARK,
                1.,
            );
        }
        m.quad(first, first + 1, first + 2, first + 3);
    }
}

pub(super) fn draw(m: &mut Mesh, cam: Camera, sites: &[(Vec3, bool)]) {
    let mut lights = [[0.; 4]; STATIONS];
    let mut distances = [f32::INFINITY; STATIONS];
    for &(root, forge) in sites {
        let delta = root - cam.eye;
        let dist = delta.length_squared();
        if !dist.is_finite() || dist > 98. * 98. {
            continue;
        }
        let seed = noise(root.x * 0.38 + root.z * 0.71);
        let p = root + Y * if forge { 0.914 } else { 0.142 };
        let i = distances.partition_point(|d| *d < dist);
        if i < STATIONS && dist < 77. * 77. {
            let t = cam.t + seed * 17.;
            let pulse = 1.
                + 0.091 * (t * 9.41).sin()
                + 0.044 * (t * 16.5 + 1.7).sin()
                + 0.076 * (t * 5.79 - 1.1).cos();
            let fade = ((77. - dist.sqrt()) / 17.).clamp(0., 1.);
            let power = pulse * fade * if forge { -1. } else { 1. };
            distances.copy_within(i..STATIONS - 1, i + 1);
            lights.copy_within(i..STATIONS - 1, i + 1);
            lights[i] = p.extend(power).to_array();
            distances[i] = dist;
        }
        // Keep nearby geometry available for third-person photos and for
        // grazing screen edges. Emit no hidden mesh behind a distant diver.
        if delta.dot(cam.dir()) < -4. {
            continue;
        }
        let shape = forge as usize + if dist < 18. * 18. { 0 } else { 2 };
        SHAPES[shape].add(m, root, if forge { 0. } else { seed * TAU });
        if dist < 19. * 19. {
            sparks(m, cam, p, seed, forge)
        }
    }
    LAMPS.with(|v| v.set(lights));
    // Underwater glowpots illuminate the rock face without a flame or
    // smoke volume. The light is centered on the actual glowing glass.
    super::routes::lights(|p, cool| {
        let distance = p.distance_squared(cam.eye);
        if distance > 46. * 46. {
            return;
        }
        let power = if cool {
            2.0 + (0.97 + 0.068 * (cam.t * 1.71 + p.z).sin())
                * ((46. - distance.sqrt()) / 9.).clamp(0.001, 1.)
        } else {
            0.73 + 0.031 * (cam.t * 7.39 + p.x).cos()
        };
        push_lamp(p, cam, false, power)
    });
    super::harbor::lights(cam, |p, power| push_lamp(p, cam, false, power));
}

pub(super) fn guide(m: &mut Mesh, p: Vec3, valid: bool, forge: bool) {
    let color = if valid {
        vec3(0.076, 1., 0.62)
    } else {
        vec3(1., 0.073, 0.017)
    };
    let r = if forge { 1.065 } else { 0.86 };
    let top = if forge { 1.006 } else { 0.27 };
    let line = |m: &mut Mesh, a: Vec3, b: Vec3| rod(m, a, b, 0.018, 5, color, 1.);
    for j in 0..24 {
        let a = TAU * j as f32 / 24.;
        let b = TAU * (j + 1) as f32 / 24.;
        let x = radial(a);
        for (y, s) in [(0.047, r), (top, if forge { 0.68 } else { 0.61 })] {
            let origin = p + Y * y;
            line(m, origin + x * s, origin + radial(b) * s);
        }
        if j % 6 == 0 {
            line(
                m,
                p + x * r + Y * 0.046,
                p + x * if forge { 0.68 } else { 0.61 } + Y * top,
            );
        }
    }
    for v in [-1., 1.] {
        let a = radial(v * 0.69);
        line(m, p - a * 0.49 + Y * top, p + a * 0.49 + Y * top);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_lights_are_contiguous_and_cleared_on_change() {
        let mut cam = Camera::new();
        cam.eye = Vec3::ZERO;
        let mut m = Mesh::default();
        let mut sites = (1..=12)
            .rev()
            .map(|i| (vec3(i as f32, 0., 0.), i % 2 == 0))
            .collect::<Vec<_>>();
        sites.push((vec3(f32::NAN, 0., 0.), false));
        draw(&mut m, cam, &sites);
        let first = lights();
        for (j, item) in first.iter().enumerate() {
            assert_eq!(item[0], (j + 1) as f32);
            assert_eq!(item[3] < 0., j % 2 == 1);
        }
        cam.t += 0.091;
        draw(&mut m, cam, &sites[..1]);
        assert_ne!(first[0][3], lights()[0][3]);
        assert_eq!(lights()[1], [0.; 4]);
        draw(&mut m, cam, &[]);
        assert_eq!(lights(), [[0.; 4]; STATIONS]);
    }
    #[test]
    fn both_tiers_and_placement_marks_have_finite_geometry() {
        for model in SHAPES.iter() {
            assert!(model.v.len() > 200 && model.i.len() % 3 == 0);
            assert!(model.i.iter().all(|&i| (i as usize) < model.v.len()));
            for v in &model.v {
                assert!(Vec3::from(v.n).is_normalized());
                let p = Vec3::from(v.p);
                assert!(p.is_finite() && p.with_y(0.).length() < 1.11);
            }
        }
        for forge in [true, false] {
            let mut m = Mesh::default();
            guide(&mut m, Vec3::ZERO, !forge, forge);
            assert!(m.vtx.iter().all(|v| Vec3::from(v.n).is_normalized()));
        }
    }
    #[test]
    fn light_and_volume_shaders_validate() {
        use wgpu::naga::{
            front::wgsl,
            valid::{Capabilities, ValidationFlags, Validator},
        };
        let lens = concat!(include_str!("shared.wgsl"), include_str!("lens.wgsl"));
        for source in [&super::super::render::SHORE_SOURCE.concat(), lens] {
            let ast =
                wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
            Validator::new(ValidationFlags::all(), Capabilities::all())
                .validate(&ast)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
        }
    }
}

pub(super) fn preview(m: &mut Mesh, p: Vec3, forge: bool) {
    SHAPES[forge as usize].add(
        m,
        p,
        if forge {
            0.
        } else {
            noise(p.x * 0.38 + p.z * 0.71) * TAU
        },
    )
}
pub(super) fn lamp(pos: Vec3, cam: Camera, hand: bool) {
    if pos.distance_squared(cam.eye) > 46. * 46. || pos.y < cam.sea() {
        return;
    }
    let pulse = 0.034 * (cam.t * 12.5 + pos.x).sin() + 0.047 * (cam.t * 7.4).cos();
    push_lamp(pos, cam, hand, (if hand { 0.68 } else { 0.43 }) + pulse)
}
fn push_lamp(pos: Vec3, cam: Camera, hand: bool, power: f32) {
    LAMPS.with(|slot| {
        let mut a = slot.get();
        let d = pos.distance_squared(cam.eye);
        let i = if hand {
            0
        } else {
            a.iter()
                .position(|l| l[3] == 0. || vec3(l[0], l[1], l[2]).distance_squared(cam.eye) > d)
                .unwrap_or(STATIONS)
        };
        if i == STATIONS {
            return;
        }
        a.copy_within(i..STATIONS - 1, i + 1);
        a[i] = pos.extend(power).to_array();
        slot.set(a)
    })
}
