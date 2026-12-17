//! The decorated trade stations use the same joinery, ceramics and site
//! transform as all other household pieces. Cache in local space.
use super::super::furnish::{ARMOUR_STAND, BREW, ENCHANT, LAPIDARY};
use super::*;

const GILT: Vec3 = v(0.98, 0.71, 0.29);
const LIGHT: f32 = 110.;
static STATIONS: [OnceLock<Shape>; 4] = [const { OnceLock::new() }; 4];

pub(in crate::island) fn station(m: &mut Mesh, s: Site) {
    let Some(cell) = STATIONS.get(s.k.wrapping_sub(BREW)) else {
        return;
    };
    let model = cell.get_or_init(|| {
        let mut mesh = Mesh::default();
        let a = &mut Art {
            m: &mut mesh,
            fine: true,
        };
        match s.k {
            BREW => still(a),
            ENCHANT => lectern(a),
            LAPIDARY => lapidary(a),
            ARMOUR_STAND => armour_stand(a),
            _ => unreachable!(),
        }
        Shape(mesh.vtx, mesh.idx)
    });
    place(m, s, model, "");
}

fn armour_stand(a: &mut Art) {
    // A turned oak stand carries a fluted cuirass, shoulder plates and a
    // closed sallet. The brass straps and visor face the interaction side.
    let steel = v(0.26, 0.36, 0.43);
    for hand in [-1., 1.] {
        let x = 0.29 * hand;
        a.beam(
            v(x, 0.046, -0.305),
            v(x, 0.046, 0.305),
            0.092,
            0.092,
            WALNUT,
        );
        a.beam(v(x, 0.115, 0.), v(0., 0.6, 0.), 0.073, 0.072, TEAK);
        for z in [-0.216, 0.216] {
            a.band(v(x, 0.092, z), 0.025, 0.013, BRASS, METAL);
        }
    }
    a.board(Y * 0.137, 0.81, 0.136, 0.09, TEAK);
    a.vessel(
        O,
        &[(0.115, 0.1), (0.21, 0.1), (0.265, 0.06), (1.61, 0.05)],
        WALNUT,
        OAK,
    );
    a.board(Y * 1.35, 0.93, 0.13, 0.115, TEAK);
    a.vessel(
        O,
        &[
            (0.81, 0.25),
            (0.96, 0.18),
            (1.23, 0.27),
            (1.33, 0.262),
            (1.45, 0.116),
        ],
        steel,
        METAL,
    );
    for (y, r) in [(0.81, 0.25), (0.88, 0.22), (0.96, 0.183), (1.45, 0.118)] {
        a.hoop(Y * y, Y, r, 0.014, BRASS, METAL);
    }
    for hand in [-1., 1.] {
        for j in 0..3 {
            let p = v(
                hand * (0.32 + 0.023 * j as f32),
                1.27 - j as f32 * 0.079,
                0.,
            );
            a.vessel(
                p,
                &[(0., 0.145), (0.088, 0.124), (0.16, 0.018)],
                steel * (1.2 - j as f32 * 0.11),
                METAL,
            );
            a.hoop(p, Y, 0.146, 0.008, BRASS, METAL);
            a.round(p + v(0., 0.034, 0.135), 0.013, GILT, METAL);
        }
        a.chain(
            &[
                v(hand * 0.056, 1., 0.181),
                v(hand * 0.149, 1.24, 0.23),
                v(hand * 0.152, 1.35, 0.195),
            ],
            0.012,
            GILT,
            METAL,
        );
    }
    a.vessel(
        O,
        &[
            (1.50, 0.169),
            (1.56, 0.159),
            (1.72, 0.164),
            (1.812, 0.115),
            (1.86, 0.036),
        ],
        steel,
        METAL,
    );
    a.band(Y * 1.659, 0.17, 0.04, IRON, METAL);
    a.hoop(Y * 1.707, Y, 0.175, 0.013, BRASS, METAL);
    a.slab(v(0., 1.649, 0.171), v(0.032, 0.118, 0.025), BRASS, METAL);
    a.round(Y * 1.865, 0.035, GILT, METAL);
}

fn bench(a: &mut Art, h: f32, d: f32, wood: Vec3) {
    cabinet::legs(a, 0.788, d - 0.105, h - 0.068);
    cabinet::planks(a, h, 0.935, d, 5, wood);
    for sign in [-1., 1.] {
        let x = sign * 0.788;
        a.beam(
            v(x, 0.226, -d + 0.105),
            v(x, 0.226, d - 0.105),
            0.067,
            0.075,
            WALNUT,
        );
        a.beam(
            v(x, h - 0.13, -d + 0.105),
            v(x, h - 0.13, d - 0.105),
            0.06,
            0.115,
            WALNUT,
        );
        a.board(
            v(0., h - 0.13, sign * (d - 0.106)),
            1.565,
            0.086,
            0.113,
            WALNUT,
        );
        a.slab(
            v(0., h - 0.036, sign * (d + 0.001)),
            v(1.827, 0.011, 0.011),
            BRASS,
            METAL,
        );
        for z in [-1., 1.] {
            let base = v(x, 0., z * (d - 0.105));
            a.band(base + Y * 0.043, 0.052, 0.023, BRASS, METAL);
            a.hoop(base + Y * (h - 0.202), Y, 0.049, 0.008, BRASS, METAL);
        }
    }
    a.board(v(0., 0.226, 0.), 1.633, 0.146, 0.097, wood);
    for i in -1..=1 {
        cabinet::drawer(
            a,
            v(i as f32 * 0.488, h - 0.143, d - 0.052),
            0.48,
            0.126,
            wood,
        );
    }
}

fn still(a: &mut Art) {
    let h = 0.716;
    bench(a, h, 0.537, TEAK);
    // The copper onion sits on a vented burner with a peened flange.
    let pot = v(-0.476, h, -0.08);
    a.vessel(
        pot,
        &[(0., 0.303), (0.052, 0.302), (0.09, 0.273), (0.126, 0.264)],
        IRON,
        METAL,
    );
    for j in 0..14 {
        let radial = circle(j, 14);
        a.bead(
            pot + radial * 0.296 + Y * 0.052,
            Y,
            0.029,
            0.014,
            v(1., 0.388, 0.076),
            LIGHT,
        );
    }
    a.vessel(
        pot,
        &[
            (0.1, 0.236),
            (0.125, 0.305),
            (0.18, 0.341),
            (0.326, 0.348),
            (0.369, 0.341),
            (0.399, 0.319),
            (0.429, 0.28),
            (0.49, 0.205),
            (0.566, 0.14),
            (0.65, 0.092),
            (0.704, 0.085),
            (0.733, 0.078),
        ],
        COPPER,
        METAL,
    );
    for (y, r) in [
        (0.15, 0.327),
        (0.352, 0.344),
        (0.41, 0.305),
        (0.692, 0.091),
        (0.725, 0.086),
    ] {
        a.hoop(pot + Y * y, Y, r, 0.014, BRASS, METAL);
    }
    for j in 0..24 {
        a.round(pot + circle(j, 24) * 0.347 + Y * 0.313, 0.0115, GILT, METAL);
    }
    let lid = pot + Y * 0.72;
    // Capped gooseneck sweeps into a continuous descending copper helix.
    let axis = v(0.166, h, -0.19);
    let mut path = vec![
        lid,
        lid + Y * 0.044,
        lid + v(0.026, 0.077, 0.),
        lid + v(0.104, 0.092, 0.),
        axis + v(-0.142, 0.775, 0.108),
    ];
    for j in 0..=96 {
        let t = j as f32 / 96.;
        let angle = 2.5 * TAU * t + TAU * 0.5;
        path.push(axis + v(0.178 * angle.cos(), 0.709 - 0.463 * t, 0.178 * angle.sin()));
    }
    path.extend([
        axis + v(0.178, 0.219, 0.079),
        axis + v(0.178, 0.197, 0.208),
        axis + v(0.178, 0.128, 0.208),
    ]);
    a.chain(&path, 0.025, COPPER * 1.23, METAL);
    for j in [2, 4, 5, 35, 65, 95, 102] {
        let p = path[j];
        let n = (path[j + 1] - p).normalize();
        a.rod(p, p + n * 0.022, 0.032, BRASS, METAL);
    }
    dishes::cup(a, axis + v(0.178, 0., 0.208), BLUE);

    let barrel = v(0.663, h, -0.222);
    a.vessel(
        barrel,
        &[
            (0., 0.181),
            (0.058, 0.194),
            (0.269, 0.221),
            (0.411, 0.216),
            (0.561, 0.185),
            (0.595, 0.178),
        ],
        TEAK,
        OAK,
    );
    for (y, r) in [
        (0.041, 0.197),
        (0.156, 0.215),
        (0.425, 0.22),
        (0.551, 0.194),
    ] {
        a.band(barrel + Y * y, r, 0.031, IRON, METAL);
        a.hoop(barrel + Y * (y + 0.016), Y, r, 0.004, BRASS, METAL)
    }
    for j in 0..15 {
        let d = circle(j, 15);
        a.chain(
            &[
                barrel + d * 0.184 + Y * 0.006,
                barrel + d * 0.222 + Y * 0.27,
                barrel + d * 0.217 + Y * 0.41,
                barrel + d * 0.18 + Y * 0.591,
            ],
            0.004,
            WALNUT,
            OAK,
        )
    }
    let tap = barrel + v(0., 0.239, 0.312);
    a.rod(tap - Z * 0.108, tap, 0.022, BRASS, METAL);
    a.rod(tap - Y * 0.058, tap + Y * 0.043, 0.019, BRASS, METAL);
    a.rod(
        tap + Y * 0.043 - X * 0.043,
        tap + Y * 0.043 + X * 0.043,
        0.012,
        WALNUT,
        OAK,
    );
    // Pale green hop cones in a shallow earthenware bowl.
    let b = v(0.67, h, 0.302);
    dishes::bowl(a, b, 0.163, 0.117, WINE, HONEY);
    for j in 0..9 {
        let cone = b + circle(j, 9) * 0.09 + Y * 0.108;
        let n = (circle(j, 9) * 0.43 + Y).normalize();
        a.bead(cone, n, 0.059, 0.034, SAGE, CLOTH);
        for q in 0..3 {
            let f = (circle(j + 3 * q, 9) + n * 0.93).normalize();
            a.bead(
                cone + f * 0.022,
                f,
                0.036,
                0.016,
                SAGE * (1.15 + q as f32 * 0.16),
                CLOTH,
            );
        }
    }
    for (i, color) in [SEA, BLUE, WINE].iter().enumerate() {
        dishes::bottle(
            a,
            v(-0.217 + i as f32 * 0.224, h, 0.35),
            0.244 + i as f32 * 0.034,
            0.077,
            *color,
        );
    }
    for j in 0..4 {
        let x = -0.75 + 0.128 * j as f32;
        let p = v(x, h, 0.369);
        a.rod(p, p + v(0.074, 0.246, 0.), 0.006, ROPE, CLOTH);
        for q in 0..4 {
            for s in [-1., 1.] {
                a.bead(
                    p + v(
                        0.059 + 0.006 * q as f32 + 0.015 * s,
                        0.186 + q as f32 * 0.026,
                        0.,
                    ),
                    v(0.65 * s, 1., 0.).normalize(),
                    0.032,
                    0.013,
                    GILT,
                    CLOTH,
                );
            }
        }
    }
    a.slab(
        v(-0.538, h + 0.049, 0.369),
        v(0.59, 0.098, 0.157),
        HONEY,
        OAK,
    );
}

// Each cut stone has a flat table, a second row of crown facets,
// a narrow girdle and a darker pavilion. Flat normals preserve sharp cuts.
fn gem(a: &mut Art, p: Vec3, r: f32, dye: Vec3, shine: bool) {
    let n = 8;
    let ring = |i: usize, rad: f32, y: f32| p + (circle(i, n) * rad + Y * y) * r;
    let material = if shine { LIGHT } else { METAL };
    for j in 0..n {
        let tint = dye * [1., 0.7, 1.35, 0.86, 0.67, 1.28, 0.82, 1.16][j];
        for (lo, l, hi, h, col) in [
            (0.32, 0.0, 0.975, 0.58, tint * 0.67),
            (0.975, 0.58, 1., 0.72, tint * 0.91),
            (1., 0.72, 0.606, 1.21, tint),
        ] {
            a.face(
                [
                    ring(j, lo, l),
                    ring(j, hi, h),
                    ring(j + 1, hi, h),
                    ring(j + 1, lo, l),
                ],
                col,
                material,
            )
        }
        for (y, rad, dir) in [(1.21, 0.606, 1.), (0., 0.32, -1.)] {
            let i = a.m.vtx.len() as u32;
            let pos = if dir > 0. {
                [p + Y * r * y, ring(j + 1, rad, y), ring(j, rad, y)]
            } else {
                [p, ring(j, rad, y), ring(j + 1, rad, y)]
            };
            let glow = dye.lerp(IVORY, 0.24) * if dir > 0. { 1. } else { 0.5 };
            for q in pos {
                a.m.v(q, Y * dir, glow, material, 1.);
            }
            a.m.tri(i, i + 1, i + 2)
        }
    }
}

fn lectern(a: &mut Art) {
    let h = 0.847;
    bench(a, h, 0.447, WALNUT);
    let plum = v(0.247, 0.082, 0.34);
    let aqua = v(0.23, 0.891, 0.87);
    a.slab(Y * (h + 0.004), v(1.24, 0.008, 0.878), plum, CLOTH);
    for s in [-1., 1.] {
        a.slab(
            v(s * 0.574, h + 0.009, 0.),
            v(0.014, 0.003, 0.861),
            GILT,
            METAL,
        );
        let foot = v(s * 0.753, h, -0.238);
        a.vessel(
            foot,
            &[
                (0., 0.109),
                (0.03, 0.104),
                (0.057, 0.052),
                (0.085, 0.034),
                (0.265, 0.017),
                (0.301, 0.063),
                (0.354, 0.084),
            ],
            BRASS,
            METAL,
        );
        a.band(foot + Y * 0.351, 0.046, 0.142, LINEN, CLOTH);
        a.bead(
            foot + Y * 0.541,
            Y,
            0.058,
            0.022,
            v(1.26, 0.655, 0.19),
            LIGHT,
        );
        a.bead(foot + Y * 0.524 + Z * 0.011, Y, 0.031, 0.014, IVORY, LIGHT);
    }
    // A curved illuminated vellum spread on a tilted wooden binding.
    let base = v(0., h + 0.072, 0.329);
    let back = v(0., 0.39, -1.).normalize();
    let normal = X.cross(back);
    let book = |x: f32, z: f32, y: f32| base + X * x + back * z + normal * y;
    a.rod(
        book(0., -0.018, -0.028),
        book(0., 0.435, -0.028),
        0.044,
        TEAK,
        OAK,
    );
    for s in [-1., 1.] {
        let page = |t: f32, z: f32, dy: f32| book(s * t, z, 0.038 * (t * 8.3).sin() + dy);
        a.sheet(
            [
                book(0., -0.018, -0.04),
                book(0.391 * s, -0.018, -0.04),
                book(0.391 * s, 0.45, -0.04),
                book(0., 0.45, -0.04),
            ],
            WINE,
            CLOTH,
        );
        a.rod(
            book(0.391 * s, -0.017, -0.04),
            book(0.391 * s, 0.45, -0.04),
            0.01,
            GILT,
            METAL,
        );
        a.beam(
            v(0.253 * s, h + 0.011, -0.04),
            book(0.253 * s, 0.351, -0.041),
            0.048,
            0.052,
            TEAK,
        );
        for i in 0..10 {
            let l = i as f32 * 0.037;
            let r = l + 0.037;
            for z in [0., 0.425] {
                a.sheet(
                    [
                        page(l, z, 0.),
                        page(r, z, 0.),
                        book(r * s, z, -0.039),
                        book(l * s, z, -0.039),
                    ],
                    LINEN,
                    CLOTH,
                );
            }
            let mut face = [
                page(l, 0., 0.),
                page(r, 0., 0.),
                page(r, 0.425, 0.),
                page(l, 0.425, 0.),
            ];
            if s < 0. {
                face.reverse()
            }
            a.face(face, IVORY, CLOTH);
        }
        a.sheet(
            [
                page(0.37, 0., 0.),
                page(0.37, 0.425, 0.),
                book(s * 0.37, 0.425, -0.039),
                book(s * 0.37, 0., -0.039),
            ],
            LINEN,
            CLOTH,
        );
        for j in 0..7 {
            let z = 0.048 + 0.034 * j as f32;
            for i in 0..5 {
                let l = 0.052 + i as f32 * 0.055;
                let col = if j == 6 { WINE } else { IRON };
                a.rod(
                    page(l, z, 0.006),
                    page(l + 0.048, z, 0.006),
                    0.003,
                    col,
                    CLOTH,
                );
            }
        }
        let glyph = |x: f32, y: f32| page(0.186 + x, 0.332 + y, 0.006);
        a.chain(
            &[
                glyph(0., 0.059),
                glyph(-0.051, 0.),
                glyph(0., -0.054),
                glyph(0.051, 0.),
                glyph(0., 0.059),
            ],
            0.007,
            WINE,
            CLOTH,
        );
        a.rod(glyph(0.0, 0.034), glyph(0.0, -0.032), 0.008, COPPER, METAL);
    }
    let ink = v(0.714, h, 0.18);
    a.vessel(
        ink,
        &[
            (0., 0.061),
            (0.027, 0.079),
            (0.094, 0.075),
            (0.121, 0.046),
            (0.145, 0.046),
        ],
        BLUE,
        METAL,
    );
    a.hoop(ink + Y * 0.142, Y, 0.046, 0.006, BRASS, METAL);
    let quill = v(0.37, 1., -0.13).normalize();
    a.rod(
        ink + Y * 0.112,
        ink + Y * 0.112 + quill * 0.375,
        0.005,
        WALNUT,
        OAK,
    );
    for j in 0..10 {
        let p = ink + Y * 0.112 + quill * (0.16 + 0.018 * j as f32);
        for s in [-1., 1.] {
            a.bead(
                p + X * 0.018 * s,
                (quill + X * 0.84 * s).normalize(),
                0.044,
                0.012,
                SEA * (1. + 0.08 * j as f32),
                CLOTH,
            )
        }
    }
    dishes::bottle(a, v(-0.729, h, 0.17), 0.254, 0.076, plum);
    // Suspended astrolabe. Twelve separate gilded hours and light points
    // provide a recognizable silhouette even behind the merchant.
    let p = v(0., 1.26, -0.234);
    a.hoop(p, Z, 0.196, 0.013, BRASS, METAL);
    a.hoop(p, v(0.86, 0.39, 0.24).normalize(), 0.17, 0.009, GILT, METAL);
    a.hoop(
        p,
        v(0.21, 0.92, -0.17).normalize(),
        0.155,
        0.006,
        aqua,
        LIGHT,
    );
    for j in 0..12 {
        let r = circle(j, 12);
        let d = v(r.x, r.z, 0.);
        a.rod(p + 0.177 * d, p + 0.213 * d, 0.007, GILT, METAL);
        if j % 3 == 0 {
            a.round(p + 0.211 * d, 0.013, aqua, LIGHT)
        }
    }
    gem(a, p - Y * 0.072, 0.106, aqua, true);
}

fn lapidary(a: &mut Art) {
    let h = 0.89;
    bench(a, h, 0.421, HONEY);
    // A treadle drive, stone grinding disc, bronze bushings and hand crank.
    let axis = v(-0.47, h + 0.283, -0.088);
    for s in [-1., 1.] {
        let hub = axis + X * (0.139 * s);
        for t in [-1., 1.] {
            a.beam(hub, hub - Y * 0.281 + Z * t * 0.186, 0.044, 0.048, TEAK);
        }
        a.rod(hub - X * 0.037, hub + X * 0.037, 0.054, BRASS, METAL);
    }
    a.lathe(
        axis,
        X,
        &[
            (-0.087, 0.192),
            (-0.071, 0.218),
            (0.071, 0.218),
            (0.087, 0.192),
        ],
        32,
        PEWTER,
        STONE,
        true,
    );
    for s in [-1., 1.] {
        a.hoop(axis + X * 0.088 * s, X, 0.108, 0.013, IRON, METAL);
        a.rod(
            axis + X * 0.084 * s,
            axis + X * 0.098 * s,
            0.071,
            BRASS,
            METAL,
        );
    }
    a.rod(axis - X * 0.282, axis + X * 0.222, 0.025, IRON, METAL);
    let crank = axis - X * 0.267;
    a.rod(crank, crank + v(0., -0.126, 0.113), 0.017, BRASS, METAL);
    a.rod(
        crank + v(0.003, -0.126, 0.113),
        crank + v(-0.125, -0.126, 0.113),
        0.023,
        WALNUT,
        OAK,
    );
    a.slab(
        v(-0.471, h + 0.018, 0.165),
        v(0.469, 0.036, 0.088),
        IRON,
        METAL,
    );
    a.slab(
        v(-0.471, h + 0.086, 0.167),
        v(0.312, 0.126, 0.031),
        PEWTER,
        METAL,
    );
    for j in 0..2 {
        let p = v(-0.803, h + 0.014, 0.27 + j as f32 * 0.076);
        a.rod(p, p + X * 0.195, 0.015, WALNUT, OAK);
        a.rod(p + X * 0.177, p + X * 0.205, 0.016, BRASS, METAL);
        a.rod(p + X * 0.207, p + X * 0.48, 0.008, PEWTER, METAL);
        a.slab(p + X * 0.496, v(0.059, 0.007, 0.022), PEWTER, METAL);
    }
    // Open gem case and a dark velvet tray. Leave the front right clear
    // for a customer to place a delivered stone or a small prop.
    let tray = v(0.203, h, 0.152);
    dishes::tray(a, tray, 0.649, 0.437);
    a.slab(
        tray + Y * 0.035,
        v(0.599, 0.009, 0.385),
        v(0.066, 0.042, 0.111),
        CLOTH,
    );
    let tones = [
        v(0.965, 0.07, 0.129),
        v(0.017, 0.856, 0.548),
        v(0.118, 0.367, 1.),
        v(0.904, 0.326, 0.028),
        v(0.655, 0.201, 1.),
        v(0.108, 0.925, 0.976),
    ];
    for (i, tint) in tones.into_iter().enumerate() {
        let p = tray
            + v(
                (i % 3) as f32 * 0.19 - 0.19,
                0.041,
                (i / 3) as f32 * 0.188 - 0.094,
            );
        a.band(p, 0.069, 0.012, BRASS, METAL);
        gem(a, p + Y * 0.012, 0.064, tint, true);
    }
    let chest = v(0.265, h, -0.249);
    a.slab(chest + Y * 0.133, v(0.798, 0.263, 0.24), WALNUT, OAK);
    for i in 0..3 {
        for j in 0..2 {
            cabinet::drawer(
                a,
                chest + v((i - 1) as f32 * 0.257, 0.071 + 0.124 * j as f32, 0.128),
                0.248,
                0.115,
                TEAK,
            )
        }
    }
    a.board(chest + Y * 0.28, 0.84, 0.279, 0.037, TEAK);
    for (i, tint) in [tones[4], tones[1], tones[2]].into_iter().enumerate() {
        let q = chest + v((i as f32 - 1.) * 0.233, 0.298, 0.);
        a.vessel(
            q,
            &[(0., 0.098), (0.024, 0.098), (0.045, 0.069), (0.071, 0.086)],
            BRASS,
            METAL,
        );
        gem(a, q + Y * 0.061, 0.095, tint, true)
    }
    let base = v(0.785, h, -0.201);
    a.vessel(
        base,
        &[(0.0, 0.109), (0.029, 0.112), (0.055, 0.036), (0.266, 0.024)],
        BRASS,
        METAL,
    );
    let shaft = base + Y * 0.249;
    let lens = shaft + v(0.02, 0.104, 0.036);
    let n = v(0.12, -0.39, 1.).normalize();
    a.hoop(lens, n, 0.11, 0.015, GILT, METAL);
    a.hoop(lens, n, 0.096, 0.004, PEWTER, METAL);
}
#[test]
fn trade_station_cache_respects_site_rotation_and_counter_space() {
    for k in [BREW, ENCHANT, LAPIDARY, ARMOUR_STAND] {
        let dims = super::super::furnish::spec(k).dims;
        let mut m = Mesh::default();
        let mut count = 0;
        for rot in 0..4 {
            let s = Site {
                k,
                p: v(2., 1., -2.),
                rot,
            };
            let base = m.vtx.len();
            let i = m.idx.len();
            station(&mut m, s);
            let mut at_floor = false;
            for vert in &m.vtx[base..] {
                let d = Vec3::from_array(vert.p) - s.p;
                let p = v(d.dot(s.right()), d.y, d.dot(s.side()));
                assert!(
                    p.abs().cmple(dims + Vec3::splat(0.0001)).all() && p.y >= -0.0001,
                    "{k} at {p:?} exceeds {dims:?}"
                );
                at_floor |= p.y.abs() < 0.001;
                assert!(
                    Vec3::from_array(vert.n).is_normalized(),
                    "{k} normal at {p:?}"
                );
                if k == LAPIDARY && p.y > 0.891 {
                    assert!(p.x < 0.60 || p.z < 0.1, "counter occupied by {p:?}")
                }
            }
            assert!(at_floor);
            for tri in m.idx[i..].chunks_exact(3) {
                let q = |n: usize| {
                    let id = tri[n] as usize;
                    assert!(id >= base);
                    Vec3::from_array(m.vtx[id].p)
                };
                assert!(
                    (q(1) - q(0)).cross(q(2) - q(0)).length_squared() > 1e-18,
                    "{k} at {:?}",
                    q(0)
                );
            }
            if rot == 0 {
                count = m.vtx.len();
                assert!(count > 1000)
            }
            assert_eq!(m.vtx.len() - base, count);
        }
    }
}
