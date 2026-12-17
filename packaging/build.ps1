[CmdletBinding()]
param(
    [string]$TargetDirectory = (Join-Path $PSScriptRoot '..\game\target'),
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..\game')
try {
    if (!$env:DXC) {
        $env:DXC = Get-ChildItem -Path 'C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64\dxc.exe' |
            Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
    }
    if (!$env:RC) { $env:RC = Join-Path (Split-Path $env:DXC) 'rc.exe' }
    foreach ($p in @($env:DXC, $env:RC)) { if (!(Test-Path -LiteralPath $p)) { throw "Missing Windows SDK tool $p" } }
    $env:CARGO_ENCODED_RUSTFLAGS = @('-C','target-feature=+crt-static','-C','link-arg=/PDBALTPATH:%_PDB%',"--remap-path-prefix=$env:USERPROFILE=build","--remap-path-prefix=$((Get-Location).Path)=game") -join [char]31
    $env:CARGO_PROFILE_RELEASE_LTO = 'false'
    $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
    $env:CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
    $env:CARGO_PROFILE_RELEASE_STRIP = 'none'
    $opts = @('build','--locked','--release','--target','x86_64-pc-windows-msvc','--bin','moonveil-shoals','--target-dir',$TargetDirectory)
    if ($Offline) { $opts += '--offline' }
    & cargo @opts
    if ($LASTEXITCODE) { throw "Cargo build failed with exit $LASTEXITCODE" }
} finally { Pop-Location }
