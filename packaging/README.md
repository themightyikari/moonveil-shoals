# Packaging Shoals 45.6 for Windows x64

Use a Windows x64 machine with the tools listed in the [build guide](../game/README.md). Install Inno Setup 6 with support for the modern dynamic wizard. Run the scripts in a fresh PowerShell session from the repository root.

1. Run `pwsh -File packaging/build.ps1`. This targets MSVC, uses static CRT linkage, and embeds the program resources. Add `-Offline` if the Rust dependencies are already cached.
2. Copy `Shoals.dat` from an installed copy of the [matching Windows game](https://github.com/themightyikari/moonveil-shoals/releases/tag/v0.45.6) alongside the new executable. This is the game-specific art data described in [ASSETS.md](../ASSETS.md). Setup checks its SHA-256. Keep the data inside the game.
3. Supply the compiler directory from a verified Shoals 45.6 install, or prepare the x64 DLLs and two notices from [Microsoft.Direct3D.DXC 1.9.2602.17](https://www.nuget.org/packages/Microsoft.Direct3D.DXC/1.9.2602.17). The script checks all four file hashes.
4. Build the standard installer. For the second installer, provide the root of the extracted official [Streamline 2.14.16 SDK](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16). Read the applicable terms before using it. Setup expects the unmodified release files in `bin\x64`, the two root notices, and the RTX license beside the DLLs. Do not use the development DLLs. The SDK archive's SHA-256 is `32041E51DB0CAB709A271B72A352281B690C2ABBD669A827809401A5DD23956B`.

```powershell
$compiler = "$env:LOCALAPPDATA\Programs\Moonveil Shoals\compiler"
Copy-Item -LiteralPath "$env:LOCALAPPDATA\Programs\Moonveil Shoals\Shoals.dat" -Destination 'game\target\x86_64-pc-windows-msvc\release\Shoals.dat'
$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
./packaging/setup.ps1 -CompilerDirectory $compiler -ISCC $iscc
./packaging/setup.ps1 -CompilerDirectory $compiler -ISCC $iscc -StreamlineDirectory 'D:\sdk\streamline-2.14.16'
```

Both setups go to `game/target/installers`. On the public release attach only the two EXEs and a SHA-256 file, alongside source at the matching tag. The setup scripts list each file explicitly. Never stage an entire development directory. The game runs on its own. The second package offers the optional, separately licensed NVIDIA files offline and leaves the box clear by default. A silent installation does not select this option. Skipping this option on update leaves previously installed files in place.

## Smoke test

Use a test Windows account without a prior Shoals installer registration. Install standard Setup, check the Start menu shortcut and run the following smoke test in PowerShell. These checks create a separate save folder. The game saves the floor and pier, exits, and expects both structures on the second launch.

```powershell
$env:MOONVEIL_WORLD_DIR = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
$env:COVE_PROFILE = '1'
$app = "$env:LOCALAPPDATA\Programs\Moonveil Shoals\Moonveil Shoals.exe"
$flags = '--first-seed 693417 --first-workshop --first-town --island-smoke --workshop-smoke'
$p = Start-Process -FilePath $app -ArgumentList $flags -Wait -PassThru
if ($p.ExitCode) { throw 'First launch failed' }
# Install the second edition in place before the next launch to test upgrading.
$p = Start-Process -FilePath $app -ArgumentList "$flags --recall-check" -Wait -PassThru
if ($p.ExitCode) { throw 'Reload failed' }
```

Test uninstall from Settings → Apps. Confirm the Start menu entry, registered uninstaller and packaged files are gone and the save is still present. Check the optional path on a compatible RTX GPU. The camera, torch, workshop, movement, save and controller tests do not require the DLSS files.
