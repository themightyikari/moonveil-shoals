param([string]$Study,[string]$Library)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$dst=Join-Path $PSScriptRoot '../assets/woodland'
function Convert-StandMap([string]$src,[string]$dest){
    $source=[Drawing.Bitmap]::FromFile($src)
    $canvas=[Drawing.Bitmap]::new(1024,1024,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g=[Drawing.Graphics]::FromImage($canvas)
    $g.CompositingMode=[Drawing.Drawing2D.CompositingMode]::SourceCopy
    $g.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.DrawImage($source,0,0,1024,1024)
    $g.Dispose()
    $canvas.Save((Join-Path $dst "$dest.png"),[Drawing.Imaging.ImageFormat]::Png)
    $canvas.Dispose();$source.Dispose()
}
foreach($num in 0,1){Convert-StandMap "$Study/Silhouette-$num.png" "pine$num"}
foreach($key in 'rock_moss_set_02','tree_stump_01','tree_stump_02','dead_tree_trunk','dry_branches_medium_01'){
    foreach($suffix in 'diff','nor_gl'){Convert-StandMap "$Library/$key/textures/${key}_${suffix}_1k.jpg" "${key}_$suffix"}
}
