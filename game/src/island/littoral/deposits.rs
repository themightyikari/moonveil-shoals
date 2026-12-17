//! Small, nonblocking strand deposits. Every branch, shell and stone sits
//! against the same rendered surface used by the walker.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};
const BEACH_PIECE: f32 = 3.25;
mod marram;

#[derive(Clone, Copy)]
struct Contact {
    p: Vec3,
    n: Vec3,
    t: Vec3,
    b: Vec3,
}
impl Contact {
    fn new(pos: Vec3, dir: Vec3) -> Option<Self> {
        let (p, n) = terrain::bed_contact(pos.x, pos.z);
        if n.y < 0.75
            || (p.y - pos.y).abs() > 0.27
            || terrain::in_temple(p)
            || crate::island::garrison::sites::wild_grass_blocked(p)
            || (p.y - terrain::floor(p.x, p.z)).abs() > 0.11
        {
            return None;
        }
        let b = n.cross(dir).normalize_or_zero();
        let t = b.cross(n);
        Some(Self { p, n, t, b })
    }
}

fn cobble(mesh: &mut Mesh, contact: Contact, r: f32, seed: &mut Rng) {
    let Contact { p, n, t, b } = contact;
    let stone = vec3(0.18, 0.17, 0.19).lerp(vec3(0.69, 0.65, 0.57), seed.f32())
        * vec3(1., seed.range(0.92, 1.04), seed.range(0.88, 1.22));
    let w = seed.range(0.46, 0.96);
    let h = seed.range(0.33, 0.64);
    let j = seed.sym() * 0.26;
    let base = mesh.v(p + n * (r * h), n, stone, BEACH_PIECE, 1.);
    for ring in 0..2 {
        for k in 0..7 {
            let a = k as f32 * (TAU / 7.);
            let (s, c) = a.sin_cos();
            let radial = t * (c + j * s) + b * (w * s);
            let up = if ring == 0 { 0.5 } else { -0.65 };
            let q = p + (radial * seed.range(0.83, 1.06) + n * (up * h)) * r;
            let norm = (n * up + radial * (0.6 * h)).normalize_or_zero();
            mesh.v(
                q,
                norm,
                stone * seed.range(0.9, 1.),
                BEACH_PIECE,
                if ring == 0 { 0.85 } else { 0.32 },
            );
        }
    }
    for k in 0..7 {
        let a = base + 1 + k;
        let next = base + 1 + (k + 1) % 7;
        mesh.tri(base, a, next);
        mesh.quad(a, a + 7, next + 7, next);
    }
}
fn scallop(mesh: &mut Mesh, contact: Contact, r: f32, g: &mut Rng) {
    let Contact { p, n, t, b } = contact;
    let pearl = vec3(0.99, 0.91, 0.76).lerp(vec3(0.77, 0.40, 0.31), g.f32().powi(3));
    let base = mesh.v(p - n * (r * 0.08), n, pearl * 0.53, BEACH_PIECE, 0.69);
    for j in 1..=3 {
        for k in 0..=16 {
            let a = (k as f32 / 8. - 1.) * 0.85;
            let (s, c) = a.sin_cos();
            let u = j as f32 / 3.;
            let ridge = (k % 2) as f32;
            let height = 0.32 * (u * FRAC_PI_2 * 2.).sin() + 0.05 * ridge;
            let q = p + ((t * c + b * s) * u * (1. - 0.08 * a.abs()) + n * height) * r;
            let normal = (n + t * (u - 0.45) + b * s * 0.7).normalize_or_zero();
            let v = mesh.v(q, normal, pearl * (0.85 + 0.15 * ridge), BEACH_PIECE, 0.92);
            if k > 0 {
                if j == 1 {
                    mesh.tri(base, v - 1, v)
                } else {
                    mesh.quad(v - 18, v - 1, v, v - 17)
                }
            }
        }
    }
}
fn wrack(mesh: &mut Mesh, contact: Contact, r: f32, g: &mut Rng) {
    let Contact { p, n, t, b } = contact;
    let pigment = vec3(0.27, 0.21, 0.08).lerp(vec3(0.46, 0.28, 0.09), g.f32());
    let wave = g.sym() * 0.24;
    let width = g.range(0.045, 0.116) * r;
    for j in 0..=8 {
        let u = j as f32 / 8.;
        let ripple = (u * TAU * 1.2).sin();
        let mid = p + (t * (u - 0.35) + b * ripple * wave) * r;
        let (floor, normal) = terrain::bed_contact(mid.x, mid.z);
        if (floor.y - mid.y).abs() > 0.105 || normal.y < 0.7 {
            break;
        }
        let across = b * (width * (0.26 + 0.71 * (u * 3.1).sin()));
        for side in -1..=1 {
            let s = side as f32;
            let spine = if side == 0 { 1. } else { 0. };
            let pos = floor
                + normal * (0.008 + width * (0.26 * spine + 0.23 * (1. + s * ripple)))
                + across * s;
            let v = mesh.v(
                pos,
                (n + b * 0.33 * s).normalize_or_zero(),
                pigment * (0.81 + 0.34 * spine + u * 0.14),
                BEACH_PIECE,
                0.87,
            );
            if j > 0 && side > -1 {
                mesh.quad(v - 4, v - 1, v, v - 3)
            }
        }
    }
}
fn drift(mesh: &mut Mesh, contact: Contact, length: f32, g: &mut Rng) {
    let Contact { p, t, .. } = contact;
    let sanded = vec3(0.68, 0.54, 0.38).lerp(vec3(0.39, 0.32, 0.22), g.f32());
    let r = length * g.range(0.04, 0.075);
    let phase = TAU * g.f32();
    for j in 0..=8 {
        let u = j as f32 / 8.;
        let q = p + t * (length * (u - 0.33));
        let (bed, surface) = terrain::bed_contact(q.x, q.z);
        if (bed.y - q.y).abs() > 0.18 || surface.y < 0.68 {
            break;
        }
        let b = surface.cross(t).normalize_or_zero();
        let bend = (phase + TAU * u).sin();
        let center = bed + surface * (r * 0.27) + b * (r * 0.88 * bend);
        let w = r * (1. - u * 0.84) * (1. + 0.09 * bend);
        for k in 0..8 {
            let (s, c) = (k as f32 * TAU / 8. + 0.24 * u).sin_cos();
            let radial = surface * c + b * s;
            let split = if j == 0 || j == 8 {
                t * g.sym() * w * 0.43
            } else {
                Vec3::ZERO
            };
            let color = sanded * (0.88 + 0.09 * (k % 3) as f32);
            let v = mesh.v(
                center + radial * (w * g.range(0.9, 1.12)) + split,
                radial,
                color,
                BEACH_PIECE,
                0.72 + 0.28 * c,
            );
            if j > 0 {
                let prev = if k == 0 { v + 7 } else { v - 1 };
                mesh.quad(prev - 8, v - 8, v, prev);
            }
            if k >= 2 {
                if j == 0 {
                    mesh.tri(v - k, v - 1, v)
                }
                if j == 8 {
                    mesh.tri(v - k, v, v - 1)
                }
            }
        }
    }
}

impl Survey {
    pub(in crate::island) fn decorate(&self, mesh: &mut Mesh) {
        marram::grow(self, mesh);
        let n = self.axis.len();
        for (i, &cm) in self.cm.iter().enumerate() {
            if !(-35..=900).contains(&cm) {
                continue;
            }
            let (x, z) = (i % n, i / n);
            if x == 0 || z == 0 {
                continue;
            }
            let cell_x = self.axis[x] - self.axis[x - 1];
            let cell_z = self.axis[z] - self.axis[z - 1];
            let mut seed = Rng::new(world::key(self.salt as u64, STRAND, x as i32, z as i32, 0));
            if !seed.chance(0.28 * cell_x * cell_z) {
                continue;
            }
            let u = self.axis[x] - cell_x * seed.f32();
            let v = self.axis[z] - cell_z * seed.f32();
            let (p, normal) = terrain::bed_contact(u, v);
            let Some(beach) = self.sample(p, normal.y) else {
                continue;
            };
            if beach.blend < 0.40
                || normal.y < 0.84
                || terrain::in_temple(p)
                || (p.y - terrain::floor(u, v)).abs() > 0.06
            {
                continue;
            }
            let beachward = self.toward_water(p);
            let along = beachward.cross(Vec3::Y);
            let cluster = vnoise2(u * 0.23, v * 0.23, self.salt ^ 811);
            let weight = match beach.kind {
                Kind::Swash => 0.14,
                Kind::Dune => 0.093,
                Kind::Wrack => 0.74,
                Kind::Shingle => 0.69,
            };
            if !seed.chance(weight * ramp(0.21, 0.74, cluster)) {
                continue;
            }
            let driftwood = beach.wrack > 0.37 && seed.chance(0.21);
            for j in 0..(2 + seed.below(6)) {
                let pos = p + along * seed.sym() * 0.78 + beachward * seed.sym() * 0.31;
                let Some(contact) = Contact::new(pos, along + beachward * seed.sym() * 0.87) else {
                    continue;
                };
                if j == 0 && driftwood {
                    drift(mesh, contact, seed.range(0.61, 1.64), &mut seed);
                } else if beach.wrack > 0.27 && seed.chance(0.73) {
                    wrack(mesh, contact, seed.range(0.11, 0.49), &mut seed)
                } else if beach.kind == Kind::Shingle || seed.chance(0.57) {
                    let scale = if beach.kind == Kind::Shingle {
                        0.17
                    } else {
                        0.076
                    };
                    cobble(mesh, contact, 0.022 + scale * seed.f32().powi(2), &mut seed)
                } else {
                    scallop(mesh, contact, seed.range(0.045, 0.115), &mut seed);
                }
            }
        }
    }
}
