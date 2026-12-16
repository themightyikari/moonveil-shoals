# Building Moonveil Shoals

The game uses Rust, winit and wgpu. It starts in the seeded world simulation. The shared renderer still contains modules named after Cove and the earlier aquarium.

Use Windows x64 with the MSVC Rust toolchain, Visual Studio C++ Build Tools and the Windows SDK. From this directory, open a fresh PowerShell window and adjust the SDK version as needed.

```powershell
$env:DXC = 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\dxc.exe'
$env:RC = Join-Path (Split-Path -Parent $env:DXC) 'rc.exe'
$env:RUSTFLAGS = '-C target-feature=+crt-static'
$env:CARGO_PROFILE_RELEASE_LTO = 'false'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
$env:CARGO_PROFILE_RELEASE_STRIP = 'none'
cargo build --locked --release --target x86_64-pc-windows-msvc --bin moonveil-shoals
cargo test --locked --release --target x86_64-pc-windows-msvc --bin moonveil-shoals
& '.\target\x86_64-pc-windows-msvc\release\moonveil-shoals.exe'
```

For the same shader compiler as the preview, copy the **compiler** directory from the Windows ZIP alongside the executable, including the two notice files. Its contents are listed in [third-party notices](../THIRD-PARTY.md). The game has a fallback when this directory is absent. The preview runs without the optional NVIDIA libraries.

## Code map

- [World identities and deterministic keys](src/island/world.rs)
- [Habitat generation along currents](src/island/driftbeds.rs) and [sheltered sites](src/island/hollows.rs)
- [Local wildlife](src/island/shoal/) and [controls](src/island/pilot.rs)
- [Water, terrain and animal rendering](src/island/render.rs)
- [Save library](src/island/library.rs)

Use [EXPLORE.md](../EXPLORE.md) for the controls. The smoke test uses a separate world folder. Set `MOONVEIL_WORLD_DIR` to an empty test directory and launch with `--island-smoke --first-seed 693417 --first-moonveil --sites-check` to test habitat travel without using your saves.
