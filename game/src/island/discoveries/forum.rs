//! All sections have a unique tile owner, including the ones that straddle
//! seams. Joining stones share a street parameter, never a tile-local heading.
use super::*;
use crate::{scene::env::recovery, util::Rng};
use glam::Quat;
use ruins::District;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};
mod chisels;
mod court;
mod garden;
mod road;
mod tide;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const MARBLE: f32 = 22.;
const COPPER: f32 = 20.;
const BRASS: f32 = 31.;
const GLASS: f32 = 32.;
const IVORY: Vec3 = Vec3::new(0.95, 0.87, 0.70);
const HONEY: Vec3 = Vec3::new(0.82, 0.64, 0.43);
const OXIDE: Vec3 = Vec3::new(0.16, 0.46, 0.39);
const NAVY: Vec3 = Vec3::new(0.08, 0.18, 0.225);
const JADE: Vec3 = Vec3::new(0.13, 0.73, 0.69);
const GOLD: Vec3 = Vec3::new(1., 0.75, 0.31);

fn floor(p: Vec3) -> Vec3 {
    p.with_y(terrain::rock_top(p.x, p.z))
}

#[derive(Clone, Copy)]
struct Frame {
    o: Vec3,
    x: Vec3,
    z: Vec3,
    salt: f32,
}
impl Frame {
    fn new(o: Vec3, z: Vec3, key: u64) -> Self {
        Self {
            o: floor(o),
            x: Y.cross(z),
            z,
            salt: (world::mix(key) & 0xffff) as f32 * 0.0001,
        }
    }
    fn dir(&self, v: Vec3) -> Vec3 {
        self.x * v.x + Y * v.y + self.z * v.z
    }
    fn point(&self, v: Vec3) -> Vec3 {
        self.o + self.dir(v)
    }
    fn ground(&self, x: f32, z: f32) -> Vec3 {
        let p = self.point(vec3(x, 0., z));
        vec3(x, terrain::rock_top(p.x, p.z) - self.o.y, z)
    }
}

struct Atelier<'a> {
    m: &'a mut Mesh,
    f: Frame,
}

fn owns(p: Vec3, i: i32, j: i32) -> bool {
    (p.x / 64.).floor() as i32 == i && (p.z / 64.).floor() as i32 == j
}
thread_local! {
    static APPROACHES:RefCell<Option<(u64,Vec<District>)>>=const{RefCell::new(None)};
}

// The wide parts of the plans keep their mosaic floors. Extra clear space
// in front of a monument lets the swimmer see it from outside the precinct.
pub(super) fn gap(p: Vec3) -> f32 {
    let spec = world::active();
    if spec.generator < 5 {
        return 48.;
    }
    let d = ruins::distance(spec.seed, p);
    if d < -0.5 || d > 19. {
        return d;
    }
    APPROACHES.with(|store| {
        let mut plan = store.borrow_mut();
        if plan.as_ref().is_none_or(|(seed, _)| *seed != spec.seed) {
            *plan = Some((spec.seed, ruins::districts(spec.seed)));
        }
        let mut gap = d;
        for a in &plan.as_ref().unwrap().1 {
            let delta = (p - a.monument).with_y(0.);
            if delta.length_squared() < 34. * 34. {
                let arm = a.along * 13. + Y.cross(a.along) * 4.;
                let t = delta.dot(arm) / arm.length_squared();
                gap = gap.min((delta - arm * t.clamp(0., 1.)).length() - 2.45);
            }
        }
        gap
    })
}

pub(super) fn populate(m: &mut Mesh, i: i32, j: i32) {
    let s = world::active();
    let log = std::env::var_os("MOONVEIL_RUINS_LOG").is_some();
    let center = vec3(64. * i as f32 + 32., 0., 64. * j as f32 + 32.);
    for d in ruins::districts(s.seed) {
        if (d.court - center).with_y(0.).length_squared() > 130. * 130. {
            continue;
        }
        if owns(d.court, i, j) {
            let f = Frame::new(d.court, d.along, d.key);
            let first = m.vtx.len();
            Atelier { m, f }.court(d.key);
            if log {
                eprintln!("Court {:?} {} vertices", f.o, m.vtx.len() - first);
            }
        }
        if owns(d.monument, i, j) {
            let f = Frame::new(d.monument, d.along, d.key);
            let first = m.vtx.len();
            Atelier { m, f }.monument(d.key);
            if log {
                eprintln!(
                    "Monument {:?} variant {} {} vertices",
                    f.o,
                    d.key % 3,
                    m.vtx.len() - first
                );
            }
        }
        for section in 0..11 {
            let t = 16. + 4. * section as f32;
            let (p, z) = d.road(t);
            if owns(p, i, j) {
                let f = Frame::new(p, z, d.key);
                let first = m.vtx.len();
                Atelier { m, f }.street(&d, section, t);
                if log {
                    eprintln!(
                        "Street {:?} segment {} {} vertices",
                        f.o,
                        section,
                        m.vtx.len() - first
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gate_keeps_an_open_central_swim_lane() {
        for layout in 0..4 {
            let mut g = Rng::new(world::mix(41 + layout));
            let f = Frame {
                o: Vec3::ZERO,
                x: X,
                z: Z,
                salt: 0.91,
            };
            let mut m = Mesh::default();
            let mut sculptor = Atelier { m: &mut m, f };
            if layout < 2 {
                sculptor.gate(Vec3::ZERO, 2.71, 3.641, layout == 1, &mut g);
            } else {
                sculptor.propylaea(Vec3::ZERO, 4.781, layout == 3, &mut g);
            }
            assert!(m.vtx.len() > 1000);
            for v in &m.vtx {
                let p = Vec3::from(v.p);
                assert!(p.is_finite() && Vec3::from(v.n).is_finite());
                assert!(p.x.abs() > 1. || p.y > 3.21, "layout {layout} at {p:?}");
            }
            assert!(m.idx.iter().all(|&i| (i as usize) < m.vtx.len()));
        }
    }

    #[test]
    fn district_sections_have_one_tile_owner_on_negative_boundaries() {
        for x in [-64.001, -64., -63.999, 0., 63.999, 64.] {
            let p = vec3(x, 0., -64.);
            let owners = (-2..=1).filter(|&i| owns(p, i, -1)).count();
            assert_eq!(owners, 1);
            assert!(!(-2..=1).any(|i| owns(p, i, -2)));
        }
    }
}
