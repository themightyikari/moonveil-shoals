//! Juvenile kelp follows the actual cut plant's two measured bends. Drawing
//! just the recovering plants lets the parent thicket keep its original mesh.
use super::*;

fn length(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    0.017 + 0.983 * (x * x * (3. - 2. * x))
}

fn stem(p: Vec3, guide: [Vec3; 2], t: f32) -> Vec3 {
    // Quadratic Bezier through the measured midpoint. Use linear height
    // within each half so a flattened crown cannot poke above sea level.
    let bend = 2. * guide[0] - 0.5 * (p + guide[1]);
    let point = p.lerp(bend, t).lerp(bend.lerp(guide[1], t), t);
    let y = if t < 0.5 {
        p.lerp(guide[0], t * 2.).y
    } else {
        guide[0].lerp(guide[1], t * 2. - 1.).y
    };
    point.with_y(y)
}
pub(in crate::island) fn recruits_tip(p: Vec3, guide: [Vec3; 2], age: f32) -> Vec3 {
    stem(p, guide, length(age))
}

pub(in crate::island) fn regrowth(
    m: &mut Mesh,
    p: Vec3,
    guide: [Vec3; 2],
    id: u64,
    size: f32,
    progress: f32,
    fine: bool,
) {
    let first = m.vtx.len();
    let height = (guide[1].y - p.y).max(0.12);
    let scale = size.clamp(0.32, 1.8);
    let phase = ((id >> 7) % 287) as f32 * 0.027;
    let reach = length(progress);
    let r = (scale * 0.02).clamp(0.011, 0.029) * (0.54 + 0.46 * reach);
    let root = rgb(0x52381f);
    let bronze = rgb(0xc7892a);
    let olive = rgb([0x608c30, 0x8a982e, 0x709437, 0x6b8754][id as usize % 4]);
    let light = rgb(0xe0df67).lerp(bronze, 0.3 + 0.48 * progress);
    let axis = |s: f32| stem(p, guide, s) - Y * (0.045 * (1. - s / reach).powi(4));
    let rows = if fine {
        7 + (reach * height * 2.).min(30.) as u32
    } else {
        6
    };
    pipe(m, if fine { 6 } else { 4 }, KELP, rows, |t| {
        (
            axis(t * reach),
            r * (1.36 - 0.80 * t),
            root.lerp(olive, t),
            0.72 * t * reach,
        )
    });

    // Each internode is fixed along the growing shoot. A new leaf first
    // unfurls, then broadens. Existing lower blades never slide up the stem.
    let nodes = (height * 1.5 + 8.).clamp(8., 33.) as usize;
    for j in 0..nodes {
        let t = (j as f32 + 0.12) / nodes as f32;
        if t >= reach {
            break;
        }
        if !fine && j % 2 != 0 {
            continue;
        }
        let angle = phase + j as f32 * GOLD;
        let radial = ray(angle);
        let side = radial.cross(Y);
        let open = ((reach - t) * 6.).clamp(0., 1.);
        let foot = axis(t);
        let headroom = (guide[1].y - foot.y).max(0.035);
        let extent = (scale * (0.61 + 0.19 * (angle * 3.).sin() + 0.34 * t))
            .min(height * 0.6)
            .min(headroom * 3.)
            .max(0.024)
            * (0.04 + 0.96 * open);
        let span = side * extent * (0.084 + 0.057 * open);
        let lift = (extent * (0.84 - 0.67 * open)).min(headroom * 0.60);
        let arc = (extent * (0.92 + 0.57 * (angle * 1.7).cos())).min(headroom * 1.2);
        let dir = radial * extent * (0.21 + 0.68 * open) + Y * lift;
        let bend = Y * arc + side * extent * (0.42 * angle.sin());
        let low = root.lerp(olive, 0.45 + 0.43 * t);
        let high = olive.lerp(light, 0.84 - 0.56 * open + 0.18 * t);
        let begin = m.vtx.len();
        if fine {
            let base = foot + dir * 0.121;
            pipe(m, 5, KELP, 4, |u| {
                let radius = extent * (0.008 + 0.027 * (u * PI).sin());
                (foot.lerp(base, u), radius, low.lerp(bronze, u), 0.74 * t)
            });
            ribbon(
                m,
                base,
                dir * 0.879,
                bend,
                span,
                angle,
                low,
                high,
                0.75 * t,
                0.20,
                8,
            );
        } else {
            blade(m, foot, dir, bend, span, low, high, KELP, 0.74 * t, 0.20, 3);
        }
        water::kelp_hinge(m, begin, p, foot);
    }
    for v in &mut m.vtx[first..] {
        v.motion[0] = p.x;
        v.motion[1] = p.z;
        v.motion[2] = 1. - p.y.min(0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_fronds_reach_the_original_hinge_without_detaching() {
        let p = vec3(852., -28.2, -188.);
        let guide = [p + vec3(-0.18, 7., 0.42), p + vec3(0.45, 13., 0.66)];
        let mut count = 0;
        for step in 0..=20 {
            let t = step as f32 / 20.;
            let tip = recruits_tip(p, guide, t);
            let mut m = Mesh::default();
            regrowth(&mut m, p, guide, 413, 1.35, t, true);
            assert!(m.vtx.len() >= count);
            count = m.vtx.len();
            assert!(m.idx.iter().all(|i| (*i as usize) < m.vtx.len()));
            assert!(m.vtx.iter().all(|v| {
                v.motion[0] == p.x
                    && v.motion[1] == p.z
                    && v.mat == KELP
                    && Vec3::from(v.n).is_normalized()
                    && Vec3::from(v.col).is_finite()
                    && v.p[1] <= guide[1].y + 0.1
                    && v.p[1] >= p.y - 0.20
            }));
            assert!(m.vtx.iter().any(|v| Vec3::from(v.p).distance(tip) < 0.06));
        }
        assert!(recruits_tip(p, guide, 1.).distance(guide[1]) < 0.001);
    }
}
