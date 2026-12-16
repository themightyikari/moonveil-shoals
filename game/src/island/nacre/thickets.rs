//! Fine growth lets the large forms trail away into shorter cover.
use super::*;

fn bend(m: &mut Mesh, base: usize, p: Vec3, h: f32) {
    for v in &mut m.vtx[base..] {
        v.motion[0] = 0.072 * h * ramp(0., h, v.p[1] - p.y);
    }
}

fn fern(m: &mut Mesh, p: Vec3, h: f32, hue: Vec3, g: &mut Rng) {
    let axis = radial(g.f32() * TAU);
    let side = UP.cross(axis);
    let base = m.vtx.len();
    let lean = axis * g.sym() * 0.23 + side * g.sym() * 0.17;
    let phase = TAU * g.f32();
    let stem = |t: f32| p + h * t * (UP + lean * t + side * (0.063 * (7. * t + phase).sin()));
    sweep(m, 6, 11, 0., |t| {
        (
            stem(t),
            h * (0.031 - 0.023 * t),
            ROCK.lerp(hue, t),
            0.061 + 0.24 * t,
        )
    });
    let bright = hue.lerp(PEARL_WHITE, 0.47);
    let count = 8 + g.below(7);
    for j in 0..count {
        let t = 0.096 + 0.813 * (j as f32 + g.f32()) / count as f32;
        let spread = if j % 2 == 0 { side } else { -side };
        let toward = (spread + axis * g.sym() * 0.57).normalize();
        let len = h * (1.05 - t).sqrt() * g.range(0.31, 0.63);
        let q = stem(t);
        let branch =
            |u: f32| q + len * u * (toward * (1. - 0.48 * u) + UP * (0.17 + u * 0.81) + lean);
        sweep(m, 5, 7, 0., |u| {
            (
                branch(u),
                h * (0.012 + 0.007 * (1. - u)),
                ROCK.lerp(hue, 0.28 + 0.72 * u),
                0.094 + 0.22 * u,
            )
        });
        for k in 0..6 {
            let u = (k as f32 + 0.5) / 6.;
            let tip = branch(u);
            let v = (UP + toward * g.range(-0.87, 0.15) + axis * g.sym() * 0.62 + lean).normalize();
            let r = h * g.range(0.0082, 0.014);
            let l = len * g.range(0.18, 0.43);
            sweep(m, 4, 4, 0., |x| {
                let end = ramp(0.69, 0.95, x);
                (
                    tip + l * x * (v + UP * 0.5 * x),
                    r * (1.03 + 0.29 * (x * PI).sin() - 0.27 * end),
                    hue.lerp(bright, 0.67 * end),
                    0.16 + 0.44 * end,
                )
            });
        }
    }
    bend(m, base, p, h);
}
pub(super) fn leaves(m: &mut Mesh, p: Vec3, h: f32, accent: Vec3, g: &mut Rng) {
    let phase = TAU * g.f32();
    let base = m.vtx.len();
    for i in 0..9 + g.below(7) {
        let angle = phase + 2.4 * i as f32;
        let dir = radial(angle);
        let side = UP.cross(dir);
        let color = vec3(0.08, 0.48, 0.58).lerp(accent, g.range(0.05, 0.73));
        let (size, reach) = (h * g.range(0.47, 1.24), g.range(0.24, 0.89));
        let width = size * g.range(0.029, 0.108);
        let mut prev = 0;
        for k in 0..=7 {
            let t = k as f32 / 7.;
            let sideway = (t * 4.1 + angle).sin();
            let blade = p
                + dir * h * 0.13
                + size
                    * t
                    * (UP * (1. - 0.37 * reach * t) + dir * t * reach + side * 0.19 * sideway);
            let w = width * (0.08 + (t * PI).sin().max(0.)).sqrt();
            let row = m.vtx.len() as u32;
            for j in 0..3 {
                let u = j as f32 - 1.;
                let n = (-dir * 0.88 + side * u * 0.46 + UP * t).normalize();
                let q = blade + w * (u * side + dir * (0.55 * u.abs() + 0.38 * u * sideway));
                let c = ROCK.lerp(color, t).lerp(ICE, t * t * 0.22) * (1. - 0.18 * u.abs());
                vertex(m, q, n, c, 0.025 + 0.26 * t * t, 0.);
                if k > 0 && j > 0 {
                    m.quad(prev + j - 1, prev + j, row + j, row + j - 1);
                }
            }
            prev = row;
        }
    }
    bend(m, base, p, h);
}
pub(super) fn bank(m: &mut Mesh, q: Vec3, h: f32, accent: Vec3, face: Vec3, g: &mut Rng) {
    let p = anchored(q);
    let root = p + UP * (0.07 * h);
    ellipsoid(m, p, face, vec3(0.47, 0.24, 0.32) * h, ROCK, 0.29, -1., 14);
    let hue = accent.lerp(vec3(0.94, 0.36, 0.62), g.range(0., 0.36));
    fern(m, root, h, hue, g);
    m.features.push((p + UP * (0.52 * h), face, 0.44 * h, 8));
    if h > 1.1 {
        m.block(p, h * 0.32);
    }
    for j in 0..5 {
        let dir = radial(2.4 * j as f32 + p.x);
        let at = anchored(p + dir * h * g.range(0.26, 0.72));
        if (at.y - p.y).abs() > h * 0.61 {
            continue;
        }
        if j == 0 {
            fern(m, at, 0.52 * h, ICE, g);
        }
        leaves(m, at, h * g.range(0.18, 0.56), hue, g);
        let pebble = g.range(0.031, 0.14) * h;
        ellipsoid(
            m,
            at,
            dir,
            pebble * vec3(1., 0.64, 1.32),
            ROCK.lerp(ICE, 0.23),
            0.27,
            -1.,
            10,
        );
    }
}
