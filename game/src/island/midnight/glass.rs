//! A continuous, bent arch of overlapping mineral nodules. The clear
//! diameter changes along the passage. The crystal points never cross the
//! central tube reserved for a swimmer approaching from either end.
use super::*;
fn prism(m: &mut Mesh, base: Vec3, axis: Vec3, r: f32, height: f32, color: Vec3, g: &mut Rng) {
    let root = base - axis * height * 0.14;
    let (x, z) = axis.any_orthonormal_pair();
    let angle = g.f32() * TAU;
    let radial = |i: u32| {
        let a = angle + TAU * i as f32 / 6.;
        x * a.sin() + z * a.cos()
    };
    let tip = x * r * g.sym() * 0.26 + z * r * g.sym() * 0.26;
    let crown = g.range(0.58, 0.934);
    let light = g.range(0.49, 0.79);
    let flat = g.chance(0.29);
    let width = if flat { g.range(0.29, 0.48) } else { 1. };
    let high = vec3(0.79, 0.974, 1.09);
    let glass = vec3(0.108, 0.075, 0.239);
    let lip = g.range(0.42, 0.56);
    let tiers = [
        (0., 1.17, glass, 0.11),
        (0.23, 1.02, glass.lerp(color, 0.41), 0.21),
        (lip - 0.09, 0.986, color * 0.81, 0.35),
        (lip - 0.063, 0.99, color * 0.96, 0.44),
        (lip - 0.041, 0.994, color * 0.75, 0.33),
        (crown, 0.95, color, 0.45),
        (crown + 0.016, 0.907, color.lerp(high, 0.73), 0.62),
        (crown + 0.019, 0.9, color.lerp(high, 0.23), 0.48),
        (1., 0., high, 0.76),
    ];
    for k in 0..6 {
        let a = radial(k);
        let b = radial(k + 1);
        let norm = (a + b).normalize();
        let vein = g.range(0.49, 1.03);
        let corner = g.range(0.72, 1.03);
        let seam = color.lerp(high, 0.49) * corner;
        let mut previous = 0;
        for (j, &(t, w, col, lum)) in tiers.iter().enumerate() {
            let u = ramp(crown, 1., t);
            let p = root + axis * t * height + tip * u;
            let cap = if t > crown {
                r / ((1. - crown) * height)
            } else {
                0.
            };
            let row = m.vtx.len() as u32;
            for (l, s) in [0., 0.041, 0.92, 1.].into_iter().enumerate() {
                let mut edge = a.lerp(b, s);
                edge -= x * edge.dot(x) * (1. - width);
                let n = (norm + axis * cap + 0.21 * edge).normalize_or(norm);
                let band = if l == 0 || l == 3 { 0.38 } else { 0. };
                let tint = col.lerp(seam, band * t) * vein;
                vertex(
                    m,
                    p + edge * r * w,
                    n,
                    tint,
                    lum * light + band * 0.27 * t,
                    0.,
                );
                if j > 0 && l > 0 {
                    let i = l as u32;
                    m.quad(previous + i - 1, row + i - 1, row + i, previous + i);
                }
            }
            previous = row;
        }
    }
    let steps = (height / r.max(0.25)).ceil() as i32;
    for k in 0..steps {
        let t = (k as f32 + 0.5) / steps as f32;
        m.block(
            root + axis * (height * t),
            r * 1.12 * (1. - 0.53 * ramp(crown, 1., t)),
        );
    }
}
fn bouquet(m: &mut Mesh, base: Vec3, inward: Vec3, length: f32, col: Vec3, g: &mut Rng) {
    let (x, z) = inward.any_orthonormal_pair();
    let count = 2 + g.below(7);
    let phase = g.f32() * TAU;
    for k in 0..count {
        let a = 2.4 * k as f32 + phase;
        let lateral = x * a.sin() + z * a.cos();
        let size = if k == 0 {
            length
        } else {
            length * g.range(0.185, 0.79)
        };
        let axis =
            (inward + lateral * if k == 0 { 0.104 } else { g.range(0.26, 0.82) }).normalize();
        let main = g.range(0.084, 0.235);
        let base = if k == 0 {
            base
        } else {
            base + lateral * (main * length * 0.77)
        };
        let color = col.lerp(vec3(0.34, 0.68, 0.97), g.f32() * 0.49);
        prism(m, base, axis, main * size, size, color, g);
    }
}
pub(super) fn place(m: &mut Mesh, f: &Field) {
    let mut g = Rng::new(f.key ^ 0x13caae);
    let jade = vec3(0.14, 0.973, 1.18);
    let purple = vec3(0.813, 0.36, 1.12);
    let indigo = vec3(0.212, 0.244, 1.183);
    let amethyst = vec3(0.985, 0.296, 0.754);
    let color = match g.below(4) {
        0 => jade,
        1 => amethyst,
        2 => purple,
        _ => indigo,
    };
    let side = f.side();
    let phase = g.f32() * TAU;
    let broken = g.below(5) as i32 - 2;
    let opening = g.range(0.36, 0.76);
    for k in -5i32..=5 {
        let t = k as f32 * 1.95;
        let p = anchored(f.throat(t));
        let heading = (f.throat(t + 0.1) - f.throat(t - 0.1)).normalize();
        let right = UP.cross(heading);
        let swell = (t * 0.56 + phase).sin();
        let span = 5.68 + 0.44 * swell + opening;
        let high = 6.06 + 0.53 * (t * 0.31 + phase).cos();
        let crest = 2.16;
        for j in 0..=10 {
            let crown = (j as i32 - 5).abs();
            let edge = (k.abs() == 5 && crown <= 2) || (k == broken && crown < 2);
            if edge && g.chance(0.73) {
                continue;
            }
            let a = PI * (j as f32 + g.sym() * 0.097) / 10.;
            let radial = right * a.cos() + UP * a.sin();
            let radius = g.range(1.41, 1.986);
            let delta = right * span * a.cos() + UP * (crest + high * a.sin());
            let center = p + delta + heading * g.sym() * 0.39;
            let ink = vec3(0.083, 0.106, 0.21).lerp(vec3(0.256, 0.266, 0.403), g.f32());
            let half = vec3(radius * 1.08, radius * 1.09, radius * 1.14);
            ellipsoid(m, center, heading, half, ink, 0.207, -1., 18);
            m.block(center, radius * 1.05);
            if j == 0 || j == 10 {
                let base = anchored(center) - UP * 0.36;
                let bottom = base.lerp(center, 0.26);
                ellipsoid(
                    m,
                    bottom,
                    heading,
                    vec3(radius * 1.31, 2.15, radius * 1.22),
                    ink * 0.9,
                    0.31,
                    -1.,
                    14,
                );
                m.block(bottom, radius * 1.14);
            }
            let chamfer = if j == 0 || j == 10 {
                -0.45 * UP
            } else {
                Vec3::ZERO
            };
            let inner = (-radial + chamfer + heading * g.range(-0.41, 0.41)).normalize();
            let contact = center + inner * radius * 0.88;
            let tint = if (k + j) % 3 == 0 {
                jade
            } else {
                color.lerp(purple, g.range(0.08, 0.7))
            };
            if g.chance(0.53) || k.abs() == 5 {
                let length = if crown < 3 {
                    g.range(0.61, 1.96)
                } else {
                    g.range(0.83, 2.85)
                };
                let axis = (inner + heading * (0.47 * (t * 0.56).cos())).normalize();
                bouquet(m, contact, axis, length, tint, &mut g);
            }
            if k.abs() == 5 && crown >= 2 {
                let direction =
                    (heading * (k as f32 * 0.2) + UP * 0.83 - radial * 0.65).normalize();
                let length = g.range(1.14, 2.99);
                bouquet(
                    m,
                    center + heading * (k as f32 * 0.175 * radius),
                    direction,
                    length,
                    tint,
                    &mut g,
                );
            }
            if j % 2 == 0 && g.chance(0.52) {
                let outer = center + radial * (radius * 0.84);
                let axis = (radial + UP * 0.76 + heading * g.sym() * 0.49).normalize();
                let length = g.range(1.26, 3.48);
                bouquet(m, outer, axis, length, tint, &mut g);
            }
        }
    }
    // Mineral fragments on the floor lead the eye into the vault at low tide.
    for k in -10..=10 {
        let t = k as f32 * 1.28;
        for sign in [-1., 1.] {
            let p = anchored(f.throat(t) + side * sign * g.range(2.84, 4.53));
            let direction =
                (UP + side * sign * g.sym() * 0.43 + f.along * g.sym() * 0.34).normalize();
            let length = g.range(0.48, 2.17);
            let hue = color.lerp(jade, g.f32());
            if g.chance(0.75) {
                bouquet(m, p, direction, length, hue, &mut g)
            }
        }
    }
}
