//! Local Y points out from the bank. The dry stonecrop hugs the face,
//! the grass throws an arch and the saxifrage stands on fine red stems.
use super::*;

const MOSS: f32 = 9.;

// An irregular moss bolster elongated along the contour. The last ring
// drops behind the root plane. Folded shoots emerge out of its crest.
fn cushion(m: &mut Geometry, v: usize, lod: usize) {
    let sides = [13, 8, 5][lod];
    let bands = [4, 3, 2][lod];
    let phase = v as f32 * 2.93;
    let thick = [0.18, 0.135, 0.218][v];
    let span = vec3([0.58, 0.62, 0.43][v], 0., [0.39, 0.32, 0.45][v]);
    let initial = m.points.len() as u32;
    m.points
        .push([0., thick, 0., 0., 1., 0., 0., 0., 1.09, MOSS]);
    for j in 1..=bands {
        let f = j as f32 / bands as f32;
        for i in 0..sides {
            let a = TAU * i as f32 / sides as f32;
            let d = ray(a);
            let grain = (phase + 3. * a).sin() * 0.146 + (5. * a - phase).cos() * 0.13;
            let radius = (1.42 * f).sin() * (1. + grain);
            let top = thick * (1. - 0.76 * f * f + grain * 0.57);
            let p = d * span * radius + Y * if j == bands { -0.082 } else { top };
            let n = (Y * (1. - 0.88 * f) + d * f).normalize();
            let here = m.points.len() as u32;
            let next = if i + 1 == sides {
                here + 1 - sides as u32
            } else {
                here + 1
            };
            m.points.push([
                p.x,
                p.y,
                p.z,
                n.x,
                n.y,
                n.z,
                p.x,
                p.z,
                (1.1 + grain) * (1. - 0.48 * f),
                MOSS,
            ]);
            if j == 1 {
                m.indices.extend([initial, next, here]);
            } else {
                let before = here - sides as u32;
                let after = next - sides as u32;
                m.indices.extend([before, after, here, here, after, next]);
            }
        }
    }
    let n = [13, 5, 0][lod];
    for i in 0..n {
        let a = i as f32 * GOLD + phase;
        let d = ray(a);
        let radial = 0.12 + 0.43 * ((i * 5 + 1) % 13) as f32 / 13.;
        let p = d * span * radial + Y * thick * 0.43;
        let dist = [0.16, 0.23, 0.13][v];
        let h = [0.232, 0.149, 0.254][v] + 0.066 * (a * 4.).sin();
        let tip = p + d * dist + Y * h;
        let width = [0.051, 0.065, 0.044][v] * [1., 1.38, 1.5][lod];
        m.leaf(
            p,
            tip,
            Y * 0.062,
            d.cross(Y) * width,
            [4, 2, 1][lod],
            BROAD,
            1.12 + 0.23 * a.cos(),
        );
        if lod == 0 && i % 3 == 0 {
            let stem = p + d * 0.059 + Y * 0.274;
            m.stalk(p, stem, d, 0.005, lod);
            m.leaf(
                stem,
                stem + d * 0.055 + Y * 0.048,
                Y * 0.024,
                d.cross(Y) * 0.017,
                3,
                GRAIN,
                1.03,
            );
        }
    }
}

// At the outer tiers these flowers are 2–8px across. Keep the crown's
// inclination, petal colour and pendant silhouette in a folded single fan.
fn cup(m: &mut Geometry, tip: Vec3, r: f32, a: f32, v: usize, lod: usize) {
    let mat = [ROSE, LEMON, BELL][v];
    if lod == 0 {
        petals(m, tip, a, r, mat, lod);
        return;
    }
    let sides = if lod == 1 { 8 } else { 5 };
    let y = if v == 2 { -0.96 } else { 0.44 };
    let center = m.points.len() as u32;
    m.points
        .push([tip.x, tip.y, tip.z, 0., 1., 0., 0., 0., 0.8, mat]);
    for i in 0..sides {
        let d = ray(a + TAU * i as f32 / sides as f32);
        let rim = if i % 2 == 0 { 1.13 } else { 0.81 };
        let p = tip + r * rim * (d + Y * y);
        let n = (Y - d * y).normalize();
        m.points
            .push([p.x, p.y, p.z, n.x, n.y, n.z, d.x, 1., 1.07, mat]);
        m.indices
            .extend([center, center + 1 + (i + 1) % sides, center + 1 + i]);
    }
}
fn tuft(m: &mut Geometry, v: usize, lod: usize, bloom: bool) {
    let phase = GOLD * v as f32;
    let n = if bloom {
        [10, 6, 3][lod]
    } else {
        [19, 9, 5][lod]
    };
    for i in 0..n {
        let angle = phase + i as f32 * GOLD;
        let d = ray(angle);
        let h = (i * 7 % 17) as f32 / 17.;
        let broad = bloom || v == 1;
        let span = if bloom { 0.36 } else { [0.54, 0.66, 0.426][v] };
        let height = if bloom { 0.33 } else { [0.67, 0.54, 0.94][v] };
        let tip = d * span * (0.39 + 0.67 * h) + Y * height * (1.02 - 0.74 * h);
        let bend = Y * (0.13 + 0.26 * h) * height - d * 0.053;
        let width = if broad {
            0.071
        } else {
            [0.033, 0.039, 0.023][v]
        };
        let wing = d.cross(Y) * width * [1., 1.34, 1.89][lod];
        let mat = if broad { BROAD } else { BLADE };
        m.leaf(
            -Y * 0.062 + d * 0.019,
            tip,
            bend,
            wing,
            [5, 2, 1][lod],
            mat,
            0.99 + 0.22 * angle.sin(),
        );
    }
    if bloom {
        for i in 0..[4, 2, 1][lod] {
            let a = phase + i as f32 * GOLD;
            let d = ray(a);
            let tip = d * (0.134 + 0.075 * i as f32) + Y * (0.61 - 0.058 * i as f32);
            m.stalk(-Y * 0.041, tip, d, [0.009, 0.013, 0.018][lod], lod);
            let r = (0.112 + 0.018 * a.sin()) * [1., 1.09, 1.37][lod];
            cup(m, tip, r, a, v, lod);
        }
    } else if v == 2 {
        for i in 0..[3, 2, 1][lod] {
            let d = ray(i as f32 * GOLD + phase);
            let tip = d * 0.28 + Y * (0.86 - i as f32 * 0.088);
            m.stalk(-Y * 0.048, tip, d, 0.008, lod);
            m.leaf(
                tip,
                tip + d * 0.096 + Y * 0.192,
                Y * 0.029,
                d.cross(Y) * 0.032,
                [4, 3, 2][lod],
                GRAIN,
                1.2,
            );
        }
    }
}

pub(super) fn grow(m: &mut Geometry, form: usize, lod: usize) {
    if form < 3 {
        cushion(m, form, lod)
    } else {
        tuft(m, form % 3, lod, form >= 6)
    }
}
