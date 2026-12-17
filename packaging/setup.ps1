[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$CompilerDirectory,
    [string]$Game = (Join-Path $PSScriptRoot '..\game\target\x86_64-pc-windows-msvc\release\moonveil-shoals.exe'),
    [string]$ISCC = 'ISCC.exe',
    [string]$StreamlineDirectory,
    [string]$OutDir = (Join-Path $PSScriptRoot '..\game\target\installers')
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$exe = Get-Item -LiteralPath $Game
if ($exe.VersionInfo.FileVersion -ne '0.45.6') { throw 'Expected a Shoals 45.6 release executable.' }
$dest = (New-Item -ItemType Directory -Force -Path $OutDir).FullName
$dxc = (Resolve-Path -LiteralPath $CompilerDirectory).Path
function Assert-ReleaseFile([string]$Base,[string]$Name,[string]$Expected) {
    $path = Join-Path $Base $Name
    if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $Expected) { throw "Unexpected file $Name" }
}
Assert-ReleaseFile $dxc dxcompiler.dll B86A738ECE4C05DBE2D9BBB29668A2CCB28A0740773C9B027CDC61E8D07B4D75
Assert-ReleaseFile $dxc dxil.dll 058F2F52A680C38B223A5615B7DF969DEF21F77E577562E5099D971DEDE992DE
Assert-ReleaseFile $dxc LICENSE-LLVM.txt 729615317E28DD03907E46F0FC3B5E88F7853CEE61D1A1471D2749335516B46F
Assert-ReleaseFile $dxc LICENSE-MS.txt 734F72F239FE7B07B4C7203F294C1A7CE27095687278BAB7E56D630D7C672963
$art = Join-Path $exe.DirectoryName 'Shoals.dat'
Assert-ReleaseFile $exe.DirectoryName 'Shoals.dat' 8842853412CDEB9192F2C3D64150CE969A46716882E123271E8904E04412167C
$opts = @('/Qp',"/DArtwork=$art","/DRoot=$root","/DGame=$($exe.FullName)","/DDXC=$dxc","/DOutDir=$dest")
if ($StreamlineDirectory) {
    $sdk = (Resolve-Path -LiteralPath $StreamlineDirectory).Path
    $dll = Join-Path $sdk 'bin\x64'
    Assert-ReleaseFile $dll nvngx_dlss.dll D00B5B0AB29C3CA101B70C3A5ECB3A01B7EF33766A3383A28A18623083E6123E
    Assert-ReleaseFile $dll sl.interposer.dll B1D7395AEBD7B9722841D64DCF7433680020B6A8E421F851C16D5BA0C2182EDF
    Assert-ReleaseFile $dll sl.common.dll 38EEA3B4209AFC455636EA372B5933D65FCC13BECEC6C84D101DCFC4D8648F75
    Assert-ReleaseFile $dll sl.dlss.dll 18871EEA87C90345DA97D8109FAA81EA7D5840E8D99B51B55B0E46CFA177F84E
    Assert-ReleaseFile $dll nvngx_dlss.license.txt 3027F23CA5A46DD9CB8183FBD522983A86F64D7DAAC5982912BF9F214671F294
    Assert-ReleaseFile $sdk license.txt 7B6F23E7D6F3AD6292F9308D2B42CDC3D82AE4E9B2ABB55F230279D83BEDD43D
    Assert-ReleaseFile $sdk 3rd-party-licenses.md CB251639994465F31D2178C16ACEDF1FF4F9CEF1C370A09782ED36D4C86C1DCA
    $terms = Join-Path $dest 'OptionalTerms.txt'
    $text = @('bin\x64\nvngx_dlss.license.txt','license.txt','3rd-party-licenses.md') | ForEach-Object { [IO.File]::ReadAllText((Join-Path $sdk $_)) }
    [IO.File]::WriteAllText($terms,($text -join [Environment]::NewLine),[Text.UTF8Encoding]::new($true))
    $opts += @('/DBundle',"/DSdk=$sdk","/DTerms=$terms")
}
& $ISCC @opts (Join-Path $PSScriptRoot 'Shoals.iss')
if ($LASTEXITCODE) { throw "ISCC failed with exit $LASTEXITCODE" }
