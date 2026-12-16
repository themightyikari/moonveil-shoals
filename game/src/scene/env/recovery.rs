//! Extract the original Cove geometry into rigid, local-space templates.
//! The chart chooses where these belong. Nothing here knows the camera.
use super::*;
use crate::scene::Reef;
use glam::vec3;
use std::sync::OnceLock;

/// A model first built on Cove's anchored seabed, with its local origin
/// moved to the actual footing. Materials encode the surface type at motion.x.
#[derive(Default)]
pub(crate) struct Model {
    pub vertices: Vec<SceneVertex>,
    pub indices: Vec<u32>,
    pub radius: f32,
    pub height: f32,
}

// The old Cove builds pairs in a single batch. Their berths are separated
// by 12–20 m. Split only between complete objects. This preserves the look
// of wear, cable bends and attached organisms authored in those coordinates.
fn group(id: usize, z: f32) -> usize {
    usize::from(z > [-10., -243., -120., -320., -169., -400., -61.][id])
}

// The spindle stays in the same local frame as the clock itself.
const CLOCK: Vec3 = Vec3::new(-4.535, -5.20, -388.428);
pub(crate) const AXIS: Vec3 = Vec3::new(0.3873143, 0.10381262, 0.9160844);
pub(crate) fn spindle() -> Vec3 {
    vec3(-4.651024, -2.395507, -388.702423) - CLOCK
}

fn source(id: usize) -> [Model; 2] {
    // Stable builder seeds retain the arrangement of debris and marine life
    // when a player returns. Each world provides the position, bearing, scale,
    // bottom gradient, weathering and current at that point.
    let mut mesh = Mb {
        verts: Vec::new(),
        idx: Vec::new(),
    };
    let seed = 2036;
    let mut split = usize::MAX;
    match id {
        0 => {
            wreck::build(&mut mesh);
            let berth = Vec3::from_slice(&wreck::berth(Reef::Moonveil, 0));
            // Cove applied the survey correction to the hull in its vertex
            // shader. The loose rubble already occupies world coordinates.
            for v in &mut mesh.verts {
                if v.col[3] == 8. {
                    v.pos = (Vec3::from(v.pos) + berth).to_array();
                }
            }
            split = mesh.verts.len();
            landmarks::Model {
                mb: &mut mesh,
                mat: 20.,
            }
            .sphere();
        }
        1 => outrigger::build_with_cloth(&mut mesh, seed, true),
        2 => salvage::build(&mut mesh, seed),
        3 => nautilus::build(&mut mesh, seed),
        4 => albatross::build(&mut mesh, seed),
        5 => whalefall::build(&mut mesh, seed),
        6 => {
            galley::build(&mut mesh);
            split = mesh.verts.len();
            marble::david(&mut mesh);
        }
        _ => unreachable!(),
    }
    let [large, small] = [
        [vec3(-1.80, -4.93, -20.92), vec3(0., -0.005, 0.)],
        [vec3(0., -4.40, -250.), vec3(-4.30, -3.93, -232.8)],
        [vec3(1., -5.67, -126.), vec3(-4.60, -5.68, -108.)],
        [vec3(0., -5.68, -329.), vec3(-4.65, -5.13, -308.7)],
        [vec3(1.35, -5.44, -179.51), vec3(-4.49, -5.34, -161.27)],
        [vec3(0., -5.90, -410.), CLOCK],
        [vec3(4., -6.06, -72.), vec3(-3.12, -5.22, -55.)],
    ][id];
    let group_of = |i: usize, v: &SceneVertex| {
        if split < usize::MAX {
            usize::from(i >= split)
        } else {
            group(id, v.pos[2])
        }
    };
    let mut pair = [Model::default(), Model::default()];
    let mut map = Vec::with_capacity(mesh.verts.len());
    let mut counts = [0; 2];
    for (i, v) in mesh.verts.iter().enumerate() {
        counts[group_of(i, v)] += 1;
    }
    for (item, n) in pair.iter_mut().zip(counts) {
        item.vertices.reserve_exact(n);
        item.indices.reserve_exact(n * 6);
    }
    for (i, mut v) in mesh.verts.into_iter().enumerate() {
        let k = group_of(i, &v);
        let item = &mut pair[k];
        map.push((k, item.vertices.len() as u32));
        let p = Vec3::from(v.pos) - [large, small][k];
        item.radius = item.radius.max(p.x.hypot(p.z));
        item.height = item.height.max(p.y);
        v.pos = p.to_array();
        let mut style = v.col[3] as i32;
        if style == 8 {
            // The packet's traditional float, oak and cordage tags.
            style = [21, 26, 20, 25, 3, 24, 19][v.sway[1] as usize];
        }
        if style == 28 && id == 5 {
            style = 30;
        } // exposed bone
        let emit = match style {
            29 => 0.82,
            24 => v.sway[3].clamp(0.74, 1.),
            3 if id == 5 => 0.28,
            _ => 0.,
        };
        // Cove stores linear albedo. Ocean stores display values and decodes
        // them in its land fragment shader with a power of 2.18.
        for c in &mut v.col[..3] {
            *c = c.max(0.).powf(1. / 2.18);
        }
        let speed = if id == 5 && k == 1 && v.sway[1] <= -11. {
            v.sway[2]
        } else {
            0.
        };
        let cloth = if k == 0 && id == 0 && v.col[3] == 8. && v.sway[1] == 1. {
            // The lower edge of the ragged mainsail and the streamer are free.
            v.sway[0].max(0.).sqrt() * (0.76 + 0.24 * (std::f32::consts::PI * v.sway[2]).sin())
        } else if k == 0 && id == 1 && (style == 26 || v.sway[1] == -24.) {
            v.sway[0].clamp(0., 1.)
        } else {
            0.
        };
        v.sway = [style as f32, -cloth, speed, emit];
        item.vertices.push(v);
    }
    for tri in mesh.idx.chunks_exact(3) {
        let [(k, a), (j, b), (l, c)] = [tri[0], tri[1], tri[2]].map(|i| map[i as usize]);
        assert!(
            j == k && l == k,
            "one Cove triangle crossed two separate berths"
        );
        pair[k].indices.extend([a, b, c]);
    }
    for shape in &mut pair {
        shape.indices.shrink_to_fit();
    }
    pair
}

/// Local scree reuses Cove's chipped rubble and pieces of the Marble Court.
/// The smaller stones use the same silhouette logic as the large ones.
pub(crate) fn stone(index: usize) -> &'static Model {
    static STONES: [OnceLock<Model>; 18] = [const { OnceLock::new() }; 18];
    STONES[index].get_or_init(|| {
        let mut m = Mb {
            verts: vec![],
            idx: vec![],
        };
        match index {
            16 => marble::block(&mut m, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY, 0xc6ae92),
            17 => marble::drum(&mut m, -Vec3::Y, Quat::IDENTITY, 1., 2., 0.57, true),
            _ => geology::rubble(
                &mut m,
                Vec3::ZERO,
                Vec3::ONE,
                7083 + 17 * index as u32,
                if index < 12 { 2 } else { 3 },
            ),
        }
        Model {
            vertices: m.verts,
            indices: m.idx,
            ..Default::default()
        }
    })
}

pub(crate) fn model(id: usize, small: bool) -> &'static Model {
    static MODELS: [OnceLock<[Model; 2]>; 7] = [const { OnceLock::new() }; 7];
    &MODELS[id].get_or_init(|| source(id))[small as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_ocean_models_have_local_footings_and_complete_geometry() {
        for id in 0..7 {
            for small in [false, true] {
                let m = model(id, small);
                assert!(m.vertices.len() > 10_000 && m.indices.len() % 3 == 0);
                assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
                assert!(m.radius < if small { 3. } else { 10. });
                assert!(m.height > 2. && m.height < 10.);
                assert!(m.vertices.iter().any(|v| v.pos[1] < 0.));
                assert!(m.vertices.iter().all(|v| {
                    Vec3::from(v.pos).is_finite()
                        && Vec3::from(v.nrm).is_finite()
                        && v.col.iter().all(|c| c.is_finite())
                        && v.sway.iter().all(|c| c.is_finite())
                }));
            }
        }
        let clock = model(5, true);
        for period in [60., 3600., 43200.] {
            assert!(clock
                .vertices
                .iter()
                .any(|v| (v.sway[2] * period + TAU).abs() < 0.0001));
        }
    }
}
