//! The fish tray carries its shade and lantern. Removing the tray also
//! removes the fittings, with no new deed, part keys or street obstacles.
use super::*;

const LAMP: Vec3 = vec3(0.39, 1.29, 0.);
const STORM: usize = 37;
const CLOTH: f32 = 35.;
const TEAK: Vec3 = vec3(0.404, 0.213, 0.085);
const SEA: Vec3 = vec3(0.067, 0.344, 0.354);
const LINEN: Vec3 = vec3(0.906, 0.753, 0.479);

pub(in crate::island::borough) fn fish_counter(lot: &Lot, part: &Part) -> bool {
    lot.role == 22 && part.k == 417
}

pub(in crate::island::borough) fn market_light(tray: &Part) -> Vec3 {
    tray.at(LAMP + Vec3::Y * campart::lamp(STORM))
}

pub(super) fn draw(m: &mut Mesh, tray: &Part, fine: bool) {
    // Camp stock derives its grain coordinates from local positions. World
    // coordinates can be negative, which the shader reads as wind motion.
    let first = m.vtx.len();
    let mut a = campart::Art { m, fine };
    let at = vec3;
    // The roof extends over the adjoining trade crate. All four uprights
    // sit inside the tray rim so the customer and weighing aisles stay open.
    let (left, right) = (-1.95, 1.02);
    let ridge = 2.68;
    for x in [-0.807, 0.807] {
        for side in [-1., 1.] {
            let z = side * 0.403;
            a.beam(at(x, 0.84, z), at(x, 2.41, z), 0.083, 0.083, TEAK);
            a.beam(at(x, 2.61, 0.), at(x, 2.21, side * 0.78), 0.09, 0.093, TEAK);
        }
    }
    a.beam(at(left, 2.61, 0.), at(right, 2.61, 0.), 0.087, 0.111, TEAK);
    for side in [-1., 1.] {
        a.beam(
            at(left, 2.37, side * 0.403),
            at(right, 2.37, side * 0.403),
            0.085,
            0.09,
            TEAK,
        );
        // Stripes continue across the ridge and down the scalloped hems.
        let stripe = |i: usize| left + (right - left) * i as f32 / 11.;
        for i in 0..11 {
            let dye = if i % 2 == 0 { SEA } else { LINEN };
            let (x, end) = (stripe(i), stripe(i + 1));
            let z = 0.82 * side;
            let eave = |x| at(x, 2.26, z);
            a.sheet(
                [at(x, ridge, 0.), eave(x), eave(end), at(end, ridge, 0.)],
                dye,
                CLOTH,
            );
            let hem = |t: f32| {
                let u = x + (end - x) * t;
                [eave(u), at(u, 2.14 - 0.32 * t * (1. - t), z)]
            };
            let mut prev = hem(0.);
            let n = if fine { 6 } else { 2 };
            for k in 1..=n {
                let next = hem(k as f32 / n as f32);
                a.sheet([prev[0], prev[1], next[1], next[0]], dye, CLOTH);
                prev = next;
            }
        }
    }
    a.rod(
        at(LAMP.x, 2.24, 0.),
        at(LAMP.x, 2.61, 0.),
        0.014,
        TEAK,
        106.,
    );
    for vertex in &mut m.vtx[first..] {
        vertex.p = tray.at(Vec3::from(vertex.p)).into();
        vertex.n = rotate(Vec3::from(vertex.n), tray.r).into();
    }
    campart::draw(m, STORM, tray.at(LAMP), tray.r, 0., fine, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_lane_reaches_fish_counter_in_every_rotation() {
        for turn in 0..4 {
            let d = terrain::District {
                p: vec3(118., 3., -72.),
                rx: 19.,
                rz: 19.,
                turn,
                kind: 1,
                island: 0,
            };
            let at = |x, z| d.p + rotate(vec3(x, 0., z), turn);
            for seed in [0, 1, 405, 408, 693417, u64::MAX] {
                let county = County {
                    lots: land::layout(seed, &[d]),
                    ..County::default()
                };
                let lot = &county.lots[10];
                let tray = &lot.parts[0];
                assert!(fish_counter(lot, tray));
                assert_eq!(lot.id, world::key(seed, 0x544f574e, 1, 102, 22));
                assert_eq!(
                    lot.parts.iter().map(|a| a.k).collect::<Vec<_>>(),
                    [417, 48, 345, 158, 418, 396]
                );
                assert!(tray.p.distance(at(3.47, 3.9)) < 0.03);
                let route = [at(6., 16.), at(6., 6.), at(3.47, 6.), at(3.47, 5.05)];
                for pair in route.windows(2) {
                    let cross = Vec3::Y.cross(pair[1] - pair[0]).normalize();
                    for step in 0..=80 {
                        for offset in [-0.36, 0., 0.36] {
                            let eye = pair[0].lerp(pair[1], step as f32 / 80.)
                                + cross * offset
                                + Vec3::Y * walking::EYE;
                            assert!(
                                !county.blocked(eye, walking::EYE),
                                "{seed} turn {turn} {eye}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn shade_and_lamp_leave_headroom_outside_the_tray() {
        for turn in 0..4 {
            let tray = Part::new(417, -111., 3., 73., turn);
            let dims = furnish::spec(tray.k).dims;
            for fine in [false, true] {
                let mut mesh = Mesh::default();
                draw(&mut mesh, &tray, fine);
                let mut lit = false;
                for v in mesh.vtx {
                    let p = Vec3::from(v.p);
                    let q = local(p - tray.p, turn);
                    assert!(q.is_finite() && Vec3::from(v.n).is_finite());
                    if v.mat == 4.25 && (34.0..36.0).contains(&v.motion[0]) {
                        assert!(v.motion[1] > 32., "wood or cloth lost its grain coordinates");
                    }
                    assert!(q.y > 2. || q.x.abs() < dims.x && q.z.abs() < dims.z, "{q}");
                    if v.mat == 110. {
                        assert!(market_light(&tray).distance(p) < 0.24);
                        lit = true;
                    }
                }
                assert!(lit);
            }
        }
    }
}
