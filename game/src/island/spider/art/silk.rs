use super::*;

fn thread(m: &mut Mesh, a: Vec3, b: Vec3, tint: Vec3, w: f32) {
    let delta = b - a;
    if delta.length_squared() < 0.00001 {
        return;
    }
    let axis = delta.normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let base = m.vtx.len() as u32;
    for i in 0..3 {
        let (s, c) = (i as f32 * TAU / 3.).sin_cos();
        let n = u * c + v * s;
        m.v(a + n * w, n, tint, BLACK, 1.);
        m.v(b + n * w, n, tint * 0.81, BLACK, 1.);
        let j = base + 2 * i;
        let k = base + (2 * i + 2) % 6;
        m.quad(j, k, k + 1, j + 1)
    }
}
pub(super) fn draw(web: &Web, m: &mut Mesh, c: Camera) {
    for nest in &web.nests {
        let d = nest.hub - c.eye;
        if d.length_squared() > 19. * 19. || d.dot(c.dir()) < -2.8 {
            continue;
        }
        let live = web
            .hunters
            .iter()
            .any(|h| h.hp > 0 && nest.ids.contains(&h.id));
        let fine = d.length_squared() < 10. * 10.;
        let t = c.t * 1.54 + unit(nest.ids[0]) * TAU;
        let hub = nest.hub + X * (0.017 * t.cos());
        let silk = vec3(0.53, 0.69, 0.72);
        for (j, &a) in nest.anchors.iter().enumerate() {
            let b = nest.anchors[(j + 1) % 8];
            thread(m, hub, a, silk, 0.009);
            for k in 1..=if fine { 5 } else { 3 } {
                let w = k as f32 * if fine { 0.146 } else { 0.208 };
                let x = hub.lerp(a, w);
                let y = hub.lerp(b, w);
                let mid = (x + y) * 0.5 - Y * (0.051 * w);
                thread(m, x, mid, silk * 0.81, 0.004);
                thread(m, mid, y, silk * 0.81, 0.004);
            }
            if j % 2 == 0 && a.y > hub.y + 0.38 {
                let pivot = a.lerp(hub, 0.27);
                let point =
                    pivot - Y * ((pivot.y - hub.y) * 0.44) + Z * (0.021 * (t + j as f32).sin());
                thread(m, pivot, point, silk, 0.013);
                let axis = Mat3::from_rotation_y(j as f32);
                bead(
                    m,
                    point,
                    axis,
                    vec3(0.118, 0.176, 0.12),
                    vec3(0.47, 0.48, 0.347),
                    BLACK,
                );
                if fine {
                    for g in 0..7 {
                        let q =
                            point + heading(g as f32 * 2.4) * 0.085 - Y * (0.03 + 0.014 * g as f32);
                        bead(m, q, axis, vec3(0.056, 0.072, 0.054), silk * 0.9, BLACK);
                        if live && g % 2 == 1 {
                            let glow =
                                vec3(0.256, 0.81, 0.519) * (0.86 + 0.16 * (t + g as f32).sin());
                            bead(m, q - Y * 0.058, axis, Vec3::splat(0.022), glow, EYES);
                        }
                    }
                }
            }
        }
        if fine {
            // Shed carapaces and rib fragments trail out from the clutch. Every
            // floor attachment is sampled independently and has no collision.
            for j in 0..7 {
                let s = unit(nest.ids[0] ^ ((j + 60) as u64));
                let bearing = TAU * s;
                let p = nest.p + heading(bearing) * (0.66 + s * 0.59);
                let base = p.with_y(terrain::floor(p.x, p.z));
                if (base.y - nest.p.y).abs() > 0.53 {
                    continue;
                }
                let axis = Mat3::from_rotation_y(bearing) * Mat3::from_rotation_z(s * 0.5);
                bead(
                    m,
                    base,
                    axis,
                    vec3(0.096, 0.041, 0.147),
                    vec3(0.13, 0.15, 0.144),
                    BLACK,
                );
                for z in [-0.073, 0., 0.073] {
                    let mid = base + Y * 0.057 + axis.z_axis * z;
                    thread(
                        m,
                        mid - axis.x_axis * 0.077 - Y * 0.052,
                        mid,
                        vec3(0.59, 0.48, 0.301),
                        0.012,
                    );
                    thread(
                        m,
                        mid + axis.x_axis * 0.077 - Y * 0.052,
                        mid,
                        vec3(0.59, 0.48, 0.301),
                        0.012,
                    );
                }
            }
        }
    }
}
