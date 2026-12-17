# Building Moonveil Shoals

For a release build, see [packaging the Windows installers](../packaging/README.md). Both editions share the same executable. An unmodified copy of the extracted official Streamline SDK is optional when building Setup.

## Run a source build

Install [Shoals 45.6 for Windows](https://github.com/themightyikari/moonveil-shoals/releases/tag/v0.45.6) for the matching game artwork. The source compiles without the installer. Running the game or the art tests needs its **Shoals.dat** alongside the executable or at the path in **MOONVEIL_ART_FILE**. Both installers provide the same data. The [artwork inventory](../ASSETS.md) explains why some models ship only in the game. No developer account, GPU add-on or separate asset purchase is required.

The simulation tests change the active world. Run them serially so another test cannot switch the world mid-assertion. The game directory supplies this default for Cargo.

## Geometry detail

The default preview selects detail from projected size in internal render pixels. Zoom and render resolution both affect the choice. The woodland renderer crossfades between baked meshes. Independent animals have three tiers and a dead band around each switch. The static renderer bins triangles into spatial sectors and simplifies connected edges without merging material IDs, pinned borders or incompatible motion weights. The streaming worker builds the sector indices before upload. Collision and simulation continue on the same world.

To repeat the comparison, use an unused folder for the output. The script runs the Windows preview with an isolated world folder. It captures the same camera at full geometry and automatic detail.

```powershell
./tools/detail-study.ps1 -Executable './Moonveil Shoals.exe' -OutputDirectory './study-32'
```

The per-seed `lod.csv` separates main scenery and the independent animal draws. The last five columns count full and selected animal triangles, then visible near, middle and far instances. The two PNGs use the suffixes `-source` and `-selected`. The former is the current build forced to its highest tiers. To compare during play use `--full-geometry`. Both modes retain normal streaming, frustum culling and the horizon. Counters exclude water, sky, horizon, shadow, motion-vector and post-processing passes. These checks measure mesh cost and image deltas. Profile actual frame times separately during movement.

The packed woodland geometry is in `assets/woodland/stands.bin`. Bake it from the Pine Study GLBs and Poly Haven woodland sources using Blender and `tools/bake_stands.py`. `tools/stand_maps.ps1` and `tools/pack_woodland.ps1` prepare the corresponding native images. Preserve the order of the layer pairs in `src/island/render/minerals.rs`. Run the full Rust tests with `--test-threads=1` when checking world-dependent tests. Some fixtures replace the active seed for the whole process.

The game uses Rust, winit and wgpu. It starts in the seeded world simulation. The shared renderer still contains modules named after Cove and the earlier aquarium.

Use Windows x64 with the MSVC Rust toolchain, Visual Studio C++ Build Tools and the Windows SDK. From this directory, open a fresh PowerShell window and adjust the SDK version as needed.

```powershell
$env:MOONVEIL_ART_FILE = "$env:LOCALAPPDATA\Programs\Moonveil Shoals\Shoals.dat"
$env:DXC = 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\dxc.exe'
$env:RC = Join-Path (Split-Path -Parent $env:DXC) 'rc.exe'
$env:RUSTFLAGS = '-C target-feature=+crt-static'
$env:CARGO_PROFILE_RELEASE_LTO = 'false'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
$env:CARGO_PROFILE_RELEASE_STRIP = 'none'
cargo build --locked --release --target x86_64-pc-windows-msvc --bin moonveil-shoals
cargo test --locked --release --target x86_64-pc-windows-msvc --bin moonveil-shoals -- --test-threads=1
& '.\target\x86_64-pc-windows-msvc\release\moonveil-shoals.exe'
```

For the same shader compiler as the preview, copy the **compiler** directory from an installed copy of Shoals alongside the executable, including the two notice files. Its contents are listed in [third-party notices](../THIRD-PARTY.md). The game has a fallback when this directory is absent. The preview runs without the optional NVIDIA libraries.

## Code map

- [World identities and deterministic keys](src/island/world.rs)
- [Island terrain, footpaths and plant habitats](src/island/upland.rs) and [vegetation placement](src/island/botany/terrestrial.rs)
- [Cave layout](src/island/karst.rs), [rock shells and formations](src/island/terrain/karst.rs) and [masonry](src/island/terrain/antiquities.rs)
- [Ground support, walking and transitions to swimming](src/island/walking.rs)
- [Habitat generation along currents](src/island/driftbeds.rs) and [sheltered sites](src/island/hollows.rs)
- [Marine wildlife](src/island/shoal/), [land animals](src/island/wildlife.rs) and [controls](src/island/pilot.rs)
- [Land biomes and terrain profiles](src/island/upland/geography.rs) and [animal models](src/island/wildlife/models.rs)
- [Water, terrain and animal rendering](src/island/render.rs)
- [Save library](src/island/library.rs) and [land animal memory](src/island/wildlife/memory.rs)
- [Reef scene composition](src/island/botany/water/tableaux.rs), [ground materials](src/island/groundcover.wgsl) and [landscape references](../LANDSCAPES.md)

Use [EXPLORE.md](../EXPLORE.md) for the controls. The smoke test uses a separate world folder. Set `MOONVEIL_WORLD_DIR` to an empty test directory and launch with `--island-smoke --first-seed 693417 --first-moonveil --sites-check` to test habitat travel without using your saves.

## Checking island changes

Use a different empty `MOONVEIL_WORLD_DIR` for each smoke test. Run from a writable capture directory, keeping the compiler folder beside the executable. For a local release build on Windows, these options exercise the island systems.

- `--first-seed 693417 --first-upland --island-smoke --shore-check` starts on the meadow trail, saves a land pose, checks Places, jumps off the quay and visits every island destination.
- `--island-review --upland-routes --island-routes --seed 405` captures land and coastal views. It walks the approaches and the forest loop, crosses the tidal pool both ways, retraces the mineral gallery, then tests the previous shore and submerged routes. Run in a separate output directory per seed. The app exits with an error for blocked routes and unsafe arrival poses.
- `cargo test --release --bin moonveil-shoals -- island:: --test-threads=1` includes seeded coverage checks for the terrain, openings and vegetation, plus geometry checks on the ruin meshes.

Use `--island-review --seed 405 --cave-study` for the twelve cave cameras on each inhabited island. `--quick-land` saves the first island's images and checks the others. `--walk-survey` checks routes and cave entrances without drawing images. Keep the packaged compiler next to the executable for review runs.

Preview 25 uses generator 11. Use `--v10` with `--seed` to review Shoals 23 geography. Each seed selects one to five inhabited islands and varies their positions, shorelines, ridges and relief. Small unnumbered islets can also break the surface. The Places chart uses the current seed. Saves live in the Shoals 25 directory. Use `--v9` with `--seed` to review the earlier paired layout.

Use `--island-review --wild-routes --upland-routes --island-routes --seed 693417` to check a seed. This records a chart and the Places menu plus 38 views and 26 travel checks per inhabited island. The wildlife check advances the simulation to measure movement, pursuit, flight, family following and grazing. To review animal visits, use `--island-review --wild-routes --sightings-only --seed 693417`. Use a separate output directory per seed.

For terrain-only route diagnostics use `--island-review --seed 405 --walk-survey`. The dry-land and diving probes use the real collision mesh before vegetation and herds are loaded. Run the full review and window smoke check to verify the decorated scene.
