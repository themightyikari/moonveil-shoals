//! Static sediment relief and contact shade. All channels are filtered together
//! so tiny shell chips and sand slopes converge to their average at a distance.
use super::*;

pub const SIZE: u32 = 2048;
const N: usize = SIZE as usize;
const SCALE: f32 = 64.0;

pub fn material(scene: &Scenery) -> Vec<u8> {
    let mut contact = vec![0.0f32; N * N];
    // Project the lower edges of the static scenery. The optional garden has
    // its own vertex occlusion, which is removed when its draw is disabled.
    let end = scene.idx[scene.floor_indices as usize..scene.static_indices as usize].iter().copied().max().unwrap_or(0) as usize;
    // Per-reef rubble must not leave ghost shadows on other seabeds.
    let first = scene.idx[..scene.floor_indices as usize].iter().max().copied().unwrap_or(0) as usize + 1;
    for v in &scene.verts[first..=end] {
        if v.col[3] == SAND {
            continue;
        }
        let [x, y, z] = v.pos;
        let i = ((x + 16.) * SCALE) as usize;
        let j = ((z + 24.) * SCALE) as usize;
        if i == 0 || j == 0 || i >= N || j >= N {
            continue;
        }
        let h = y - floor_height(x, z);
        if (-0.2..1.15).contains(&h) {
            let weight = 1.0 - smoothstep(0.03, 1.15, h.abs());
            let k = j * N + i;
            contact[k] = contact[k].max(weight);
        }
    }
    // Chamfer distance in texels, with variable penalties for elevated edges.
    for i in N + 1..N * N - 1 {
        if i % N != 0 && i % N != N - 1 {
            contact[i] = contact[i]
                .max(contact[i - N].max(contact[i - 1]) - 0.0235)
                .max(contact[i - N - 1].max(contact[i - N + 1]) - 0.033);
        }
    }
    for i in (1..N * N - N - 1).rev() {
        if i % N != 0 && i % N != N - 1 {
            contact[i] = contact[i]
                .max(contact[i + N].max(contact[i + 1]) - 0.0235)
                .max(contact[i + N + 1].max(contact[i + N - 1]) - 0.033);
        }
    }

    let mut bed = vec![0.; N * N];
    let mut px = vec![0u8; N * N * 4];
    for j in 0..N {
        for i in 0..N {
            let k = j * N + i;
            let x = (i as f32 + 0.5) / SCALE - 16.;
            let z = (j as f32 + 0.5) / SCALE - 24.;
            let wash = fbm2(x * 0.46, z * 0.71, 3, 331);
            let shoal = fbm2(x * 0.13, z * 0.19, 3, 353);
            let grit = hash2(i as i32, j as i32, 19);
            // Asymmetric lee faces, patches of calm and intersecting crests.
            let p = z * 9.7 + x * 2.55 + (x * 1.38 + z * 0.72).sin() * 1.1 + wash * 6.3 + shoal * 14.;
            let q = z * 12.2 - x * 2.2 + wash * 8.1;
            let crest = lerp(p.sin() + 0.24 * (p * 2.).sin(), q.sin(), smoothstep(0.49, 0.75, shoal));
            let depth = 0.24 + smoothstep(0.22, 0.67, wash) * 0.83;
            bed[k] = crest * depth * 0.047 + (grit - 0.5) * 0.006 + (z*31.+p*0.46).sin()*0.005 + wash * 0.085;
            let aggregate = (grit - 0.5) * (0.18 + 0.44 * shoal) + (wash - 0.5) * 0.4;
            px[4 * k + 2] = to_u8(0.48 + crest * depth * 0.148 + aggregate);
            px[4 * k + 3] = to_u8(contact[k].powi(4));
        }
    }
    for j in 0..N {
        for i in 0..N {
            let k = j * N + i;
            let slope = |a: usize, b: usize| to_u8(0.5 + (bed[a] - bed[b]) * SCALE * 0.25);
            px[4 * k] = slope(j*N+i.saturating_sub(1), j*N+(i+1).min(N-1));
            px[4 * k + 1] = slope(j.saturating_sub(1)*N+i, (j+1).min(N-1)*N+i);
        }
    }
    px
}

// Scallops, fractured shell valves and grains in loose strand lines.
// Ribbed arches give the larger shells a silhouette even at grazing angles.
pub(super) fn shells(bed:floors::Bed, mb: &mut Mb, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x70d413);
    for patch in 0..54 {
        let cx = rng.range(-10.0, 10.0);
        let cz = rng.range(-7.8, 2.65);
        let hue = rng.range(0., 1.);
        for i in 0..15 {
            let x = cx + rng.sym() * 1.12;
            let z = cz + rng.sym() * 0.43 - (x - cx) * 0.25;
            let large = i == 0 && patch % 3 == 0;
            let size = if large { rng.range(0.16, 0.33) } else { rng.range(0.019, 0.087) };
            let a = rng.range(0., TAU);
            if large && residents::in_lane(x,z,size) {continue;}
            let (base,up) = bed.anchor(mb,x,z,0.);
            let side = up.cross(Vec3::new(a.cos(), 0., a.sin())).normalize();
            let fwd = side.cross(up);
            let color = mix3(hex(0xc07971), hex(0xf9e8ca), hue);
            let start = mb.verts.len() as u32;
            let (nr, na) = if large { (6, 18) } else { (2, 3) };
            for row in 0..=nr {
                let t = row as f32 / nr as f32;
                for j in 0..=na {
                    let angle = (j as f32 / na as f32 - 0.5) * 1.78;
                    let ridge = if j % 2 == 0 { 1.0 } else { 0.62 };
                    let dir = fwd * angle.cos() + side * angle.sin();
                    let h = (t * PI).sin() * angle.cos();
                    let p = base + size * (dir * (0.09 + t * 0.94) + up * (0.31 * h + ridge * 0.047 - 0.022) - fwd * 0.55);
                    let n = (up - dir * (t * PI).cos() * 0.9 + side * angle.sin() * 0.65).normalize();
                    mb.v(p, n, mul3(color, (0.39 + 0.58 * t) * ridge), 7., [0.; 4]);
                    if row > 0 && j > 0 {
                        let k = start + row * (na + 1) + j;
                        mb.quad(k - na - 2, k - 1, k, k - na - 1);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sediment_has_relief_and_local_contact_shadows() {
        let scene = build(7);
        let map = material(&scene);
        let channels = map.chunks_exact(4);
        assert_eq!(channels.len(), N * N);
        assert!(channels.clone().any(|p| p[1] < 92));
        assert!(channels.clone().any(|p| p[1] > 164));
        let dark = channels.filter(|p| p[3] > 180).count();
        assert!((200..N * N / 2).contains(&dark));
        assert!(scene.idx.iter().all(|&i| (i as usize) < scene.verts.len()));
    }
}
