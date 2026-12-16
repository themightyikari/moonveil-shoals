use super::*;

// The two valves share their hinge. Only some of the younger animals
// expose a pearl, and the mineral colour changes across each natal bed.
fn oyster(m: &mut Mesh, p: Vec3, back: Vec3, r: f32, tint: Vec3, hero: bool, g: &mut Rng) {
    let side = UP.cross(back);
    let center = p + UP * (0.24 * r);
    let phase = g.f32() * TAU;
    let tilt = if hero { 1.25 } else { g.range(0.84, 1.38) };
    let (sn, cs) = tilt.sin_cos();
    let lid = back * cs + UP * sn;
    let upper = UP * cs - back * sn;
    let base = center + back * (0.75 * r) + UP * (0.33 * r);
    ellipsoid(m, p, back, vec3(0.91, 0.33, 0.79) * r, ROCK, 0.18, -1., 24);
    mantle(m, center, back, UP, r, tint, 0.42, phase);
    let pivot = base + lid * (0.72 * r) - upper * (0.27 * r);
    mantle(
        m,
        pivot,
        lid,
        upper,
        r,
        tint.lerp(AMETHYST, 0.32),
        0.32,
        phase,
    );
    m.block(center + UP * 0.14 * r, 0.68 * r);
    m.block(pivot, 0.53 * r);
    for sign in [-1., 1.] {
        m.block(
            center + side * (0.63 * r * sign) + UP * (0.23 * r),
            r * 0.29,
        );
        m.block(pivot + side * (0.61 * r * sign), r * 0.3);
    }
    m.block(pivot + lid * (0.49 * r) + upper * (0.12 * r), r * 0.31);
    let pearl = hero || g.f32() < 0.65;
    if pearl {
        let radius = if hero {
            0.467 * r
        } else {
            g.range(0.23, 0.39) * r
        };
        let q = center + UP * (radius + 0.037 * r) - back * 0.13 * r;
        ellipsoid(
            m,
            q,
            back,
            Vec3::splat(radius),
            PEARL_WHITE.lerp(tint, 0.18),
            0.,
            -2.,
            if hero { 48 } else { 24 },
        );
        m.block(q, radius);
    }
    for i in 0..if hero { 11 } else { 4 } {
        let a = g.range(-1.88, 1.88);
        let arm = side * a.sin() + back * a.cos();
        let q = anchored(p + arm * (r * g.range(0.87, 1.32)));
        thickets::leaves(m, q, r * g.range(0.24, 0.52), tint, g);
        let color = tint.lerp(ICE, g.f32());
        lantern(
            m,
            q,
            (UP + arm * 0.35).normalize(),
            r * g.range(0.39, 1.07),
            color,
            phase + i as f32,
        );
    }
}
fn brood(m: &mut Mesh, q: Vec3, hue: Vec3, g: &mut Rng) {
    // Tiny pearls lodge in recesses beside the adult colonies.
    let axis = radial(g.f32() * TAU);
    let r = g.range(0.39, 0.87);
    let p = anchored(q);
    ellipsoid(m, p, axis, vec3(1., 0.25, 0.93) * r, ROCK, 0.27, -1., 14);
    mantle(m, p + UP * r * 0.18, axis, UP, r, hue, 0.22, g.f32() * TAU);
    let origin = p + UP * r * 0.19;
    for j in 0..4 + g.below(5) {
        let d = radial(2.4 * j as f32);
        let offset = if j == 0 { 0. } else { 0.48 + 0.12 * g.sym() };
        let bead = if j == 0 {
            r * 0.31
        } else {
            g.range(0.079, 0.17) * r
        };
        let center = origin + d * (offset * r) + UP * (bead + offset * r * 0.076);
        ellipsoid(
            m,
            center,
            d,
            bead * vec3(1., 1.13, 0.94),
            PEARL_WHITE,
            0.11,
            -2.,
            16,
        );
    }
    thickets::leaves(m, anchored(p - axis * r * 0.89), r * 0.94, hue, g);
}
pub(super) fn place(m: &mut Mesh, f: &Field) {
    let mut g = Rng::new(f.key ^ 0x63efdd3);
    let tide = ICE.lerp(BLUSH, g.range(0.12, 0.81));
    let p = anchored(f.garden);
    oyster(m, p, f.along, g.range(2.07, 2.56), tide, true, &mut g);
    // Smaller feeding colonies and stone fragments around the lip.
    for j in 0..14 {
        let off = radial(j as f32 * 2.4 + 0.6);
        let edge = anchored(p + off * g.range(1.68, 2.41));
        let size = g.range(0.18, 0.49);
        ellipsoid(
            m,
            edge,
            off,
            size * vec3(1.34, 0.73, 0.96),
            ROCK.lerp(tide, g.f32() * 0.42),
            0.24,
            -1.,
            14,
        );
        thickets::leaves(m, edge, size * g.range(1.04, 1.75), tide, &mut g);
    }
    for sign in [-1., 1.] {
        thickets::bank(
            m,
            p + f.side() * sign * 2.48 + f.along * 0.65,
            1.95,
            tide,
            -f.along,
            &mut g,
        );
        thickets::bank(
            m,
            p + f.side() * sign * 4.58 - f.along * 5.83,
            1.81,
            ICE,
            f.along,
            &mut g,
        );
        for (t, d) in [(2.4, 11.4), (6.21, 10.53), (10.21, 8.41)] {
            let q = p + f.side() * sign * (d + 0.27 * g.sym()) + f.along * t;
            thickets::bank(
                m,
                q,
                g.range(1.94, 3.39),
                BLUSH.lerp(ICE, g.f32()),
                -f.along,
                &mut g,
            );
        }
    }
    // Interrupted crescents, with a gap leading toward the cave.
    for sign in [-1., 1.] {
        for i in 0..5 {
            let t = i as f32 * 4.4 + g.sym() * 0.65 - 7.;
            let width = if sign > 0. { 7.6 } else { 6.3 };
            let q =
                f.garden + f.along * t + f.side() * sign * (width + 0.94 * g.sym() - 0.016 * t * t);
            let back = (q - f.garden).normalize();
            let color = tide.lerp(if i % 2 == 0 { BLUSH } else { ICE }, g.range(0.31, 0.91));
            let size = g.range(0.72, 1.61);
            let paired = if f.key & 1 == 1 { sign < 0. } else { sign > 0. };
            if (i == 1 && paired) || (i == 2 && !paired) || i == 3 {
                oyster(
                    m,
                    anchored(q) - UP * size * 0.067,
                    back,
                    size,
                    color,
                    false,
                    &mut g,
                );
            } else {
                thickets::bank(m, q, size * 1.49, color, -back, &mut g);
            }
            for _ in 0..(g.f32() * 3.).floor() as i32 + 1 {
                let off = radial(TAU * g.f32());
                let r = g.range(0.28, 0.68);
                let spot = anchored(q + off * (r + size + g.range(0.16, 0.95)));
                if g.chance(0.54) {
                    thickets::leaves(m, spot, 1.23 * r, color, &mut g);
                    continue;
                }
                mantle(
                    m,
                    spot + UP * r * 0.13,
                    off,
                    UP,
                    r,
                    color,
                    0.51,
                    g.f32() * TAU,
                );
                ellipsoid(
                    m,
                    spot + UP * (0.29 * r),
                    off,
                    Vec3::splat(0.31 * r),
                    color,
                    0.08,
                    0.65,
                    12,
                );
            }
        }
    }
    let mut young = Rng::new(f.key ^ 0xba82b4);
    let hand = if f.key & 2 == 0 { 1. } else { -1. };
    for n in 0..2 + young.below(3) {
        let sign = if n % 2 == 0 { hand } else { -hand };
        let dx = if n < 2 {
            young.range(2.11, 3.39)
        } else {
            young.range(1.58, 3.39)
        };
        let t = if n < 2 {
            -young.range(2.72, 4.74)
        } else {
            young.range(3.22, 6.24)
        };
        let q = p + f.side() * (sign * dx) + f.along * t;
        brood(m, q, tide.lerp(BLUSH, young.f32()), &mut young);
    }
    let rim = f.side() * hand;
    let far = p + rim * 11.89 - f.along * 2.81;
    if f.key % 4 <= 1 {
        crown::bridge(
            m,
            far,
            (f.along * 0.84 + rim * 0.44).normalize(),
            young.range(4.6, 6.41),
            ICE,
            &mut young,
        );
    } else {
        crown::fan(
            m,
            anchored(far),
            f.along,
            young.range(4.33, 6.93),
            BLUSH,
            &mut young,
        );
    }
    let reef = anchored(p - rim * 9.21 + f.along * 10.86);
    crown::fan(m, reef, f.side(), young.range(3.17, 5.65), tide, &mut young);
}
