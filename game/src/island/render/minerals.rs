//! CC0 surface scans. Adjacent array layers hold reflectance and OpenGL normals.
//! Mip chains are built once when entering the island world.
use super::*;

macro_rules! pair {
    ($name:literal) => {
        [
            include_bytes!(concat!("../../../assets/islands/", $name, "_diff_1k.png")).as_slice(),
            include_bytes!(concat!("../../../assets/islands/", $name, "_nor_gl_1k.png")).as_slice(),
        ]
    };
}
// Independent RGBA cutouts share the upload path and mip chain of the
// paired scans. They store colour plus coverage, never a tangent normal.
macro_rules! cutouts {
    ($a:literal, $b:literal) => {
        [
            include_bytes!(concat!("../../../assets/islands/", $a, "_1k.png")).as_slice(),
            include_bytes!(concat!("../../../assets/islands/", $b, "_1k.png")).as_slice(),
        ]
    };
}
macro_rules! woodland {
    ($a:literal,$b:literal) => {
        [
            include_bytes!(concat!("../../../assets/woodland/", $a, ".png")).as_slice(),
            include_bytes!(concat!("../../../assets/woodland/", $b, ".png")).as_slice(),
        ]
    };
}
static TILES: std::sync::LazyLock<[[&[u8]; 2]; 53]> = std::sync::LazyLock::new(|| [
    pair!("rock_face_03"),
    pair!("forest_ground_04"),
    pair!("rocky_trail"),
    pair!("mossy_rock"),
    pair!("bark_brown_02"),
    pair!("grass_path_2"),
    pair!("fern_02"),
    pair!("rock_moss_set_01"),
    pair!("Rock051"),
    pair!("Rock064"),
    pair!("Bark014"),
    pair!("Bark016"),
    pair!("Ground076"),
    pair!("Moss001"),
    pair!("Rock035"),
    pair!("rock_face_04"),
    pair!("coast_sand_02"),
    pair!("coral_gravel"),
    pair!("forest_leaves_04"),
    pair!("Ground037"),
    cutouts!("needles0", "needles1"),
    cutouts!("needles2", "grass_medium_01"),
    pair!("knotted_pine_bark"),
    cutouts!("LeafSet024", "LeafSet029"),
    woodland!("pine0", "pine1"),
    woodland!("rock_moss_set_02_diff", "rock_moss_set_02_nor_gl"),
    woodland!("tree_stump_01_diff", "tree_stump_01_nor_gl"),
    woodland!("tree_stump_02_diff", "tree_stump_02_nor_gl"),
    woodland!("dead_tree_trunk_diff", "dead_tree_trunk_nor_gl"),
    woodland!(
        "dry_branches_medium_01_diff",
        "dry_branches_medium_01_nor_gl"
    ),
    pair!("coral_ground_02"),
    pair!("rock_pitted_mossy"),
    pair!("rocky_terrain_02"),
    pair!("coast_sand_rocks_02"),
    pair!("rock_ground_02"),
    pair!("brown_mud_leaves_01"),
    // Reserve charts 72–74 are RGBA leaves. Layer 75 is pine albedo.
    woodland!("reserve_fern", "reserve_bush"),
    woodland!("reserve_canopy", "reserve_pine"),
    woodland!("reserve_maple", "reserve_maple_norm"),
    woodland!("reserve_twisted", "reserve_twisted_norm"),
    pair!("mossy_stone_wall"),
    pair!("medieval_blocks_02"),
    pair!("leafy_grass"),
    pair!("sparse_grass"),
    pair!("forest_floor"),
    pair!("stone_floor"),
    pair!("rock_wall_10"),
    pair!("grass_path_3"),
    // Keep building surfaces at the end. The existing world uses stable layer IDs.
    pair!("WoodPlanks_A"),
    pair!("RoofShingle_A"),
    // Diffuse maps use the original glTF texture coordinates. These are
    // six individual images, not the albedo/normal pairs used for terrain.
    [crate::artwork::bytes(0), crate::artwork::bytes(1)],
    [crate::artwork::bytes(2), crate::artwork::bytes(3)],
    [crate::artwork::bytes(4), crate::artwork::bytes(5)],
]);

fn decode(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoder = png::Decoder::new(bytes);
    // Loafbrr supplies the building scans in RGB16. The GPU array stores RGBA8.
    decoder.set_transformations(png::Transformations::STRIP_16);
    let mut png = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; png.output_buffer_size()];
    let frame = png.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if (frame.width, frame.height) != (1024, 1024) {
        return Err("Unexpected material resolution".into());
    }
    match frame.color_type {
        png::ColorType::Rgba => Ok(buf),
        png::ColorType::Rgb => Ok(buf
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect()),
        _ => Err("Unexpected terrain map format".into()),
    }
}

pub(super) fn upload(gpu: &Gpu) -> Result<wgpu::TextureView, String> {
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Island surfaces"),
        size: wgpu::Extent3d {
            width: 1024,
            height: 1024,
            depth_or_array_layers: (TILES.len() * 2) as u32,
        },
        mip_level_count: 11,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: F::Rgba8Unorm,
        usage: U::TEXTURE_BINDING | U::COPY_DST,
        view_formats: &[],
    });
    // Keep at most four full-resolution maps in flight. A thread decodes
    // one layer independently before the render thread uploads each batch.
    let layers: Vec<_> = TILES.iter().flatten().copied().collect();
    for (batch, group) in layers.chunks(4).enumerate() {
        let decoded = std::thread::scope(|scope| {
            let tasks: Vec<_> = group
                .iter()
                .map(|&bytes| scope.spawn(move || decode(bytes)))
                .collect();
            tasks
                .into_iter()
                .map(|task| {
                    task.join()
                        .map_err(|_| "Surface decode panicked".to_string())?
                })
                .collect::<Result<Vec<_>, String>>()
        })?;
        for (slot, mut data) in decoded.into_iter().enumerate() {
            let z = batch * 4 + slot;
            for level in 0..=10 {
                let size = 1024u32 >> level;
                gpu.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &tex,
                        mip_level: level,
                        origin: wgpu::Origin3d {
                            x: 0,
                            y: 0,
                            z: z as u32,
                        },
                        aspect: wgpu::TextureAspect::All,
                    },
                    &data,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * size),
                        rows_per_image: Some(size),
                    },
                    wgpu::Extent3d {
                        width: size,
                        height: size,
                        depth_or_array_layers: 1,
                    },
                );
                let side = size as usize;
                for y in 0..side / 2 {
                    for x in 0..side / 2 {
                        for c in 0..4 {
                            let a = 8 * (y * side + x) + c;
                            let b = a + side * 4;
                            data[4 * (y * (side / 2) + x) + c] = ((data[a] as u16
                                + data[a + 4] as u16
                                + data[b] as u16
                                + data[b + 4] as u16
                                + 2)
                                / 4)
                                as u8;
                        }
                    }
                }
                data.truncate(side * side);
            }
        }
    }
    Ok(tex.create_view(&wgpu::TextureViewDescriptor::default()))
}
#[test]
fn all_island_maps_decode() {
    for bytes in TILES.iter().flatten() {
        assert_eq!(decode(bytes).unwrap().len(), 1024 * 1024 * 4)
    }
}
