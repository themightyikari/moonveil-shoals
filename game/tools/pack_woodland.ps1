# Pack the woodland materials used by render/minerals.rs. Pass the folder
# containing the Shoals pine study and the earlier Shoals 24 downloads.
param([Parameter(Mandatory=$true)][string]$Source)
$ErrorActionPreference = 'Stop'
$dest = (Resolve-Path (Join-Path $PSScriptRoot '../assets/islands')).Path
$study = (Resolve-Path (Join-Path $Source 'shoals-pine')).Path
$atlases = (Resolve-Path (Join-Path $Source 'shoals-24/library/Atlases')).Path
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.IO.Compression.FileSystem

function Open-LeafMap($zip, $key) {
    $stream = $zip.GetEntry($key).Open()
    try {
        $image = [Drawing.Image]::FromStream($stream)
        try { return [Drawing.Bitmap]::new($image) } finally { $image.Dispose() }
    } finally { $stream.Dispose() }
}

function Save-WoodlandMap($name, $img, $mask=$null, $sprig=$false) {
    $area = [Drawing.Rectangle]::new(0,0,1024,1024)
    $fmt = [Drawing.Imaging.PixelFormat]::Format32bppArgb
    $canvas = [Drawing.Bitmap]::new(1024,1024,$fmt)
    $graphics = [Drawing.Graphics]::FromImage($canvas)
    $graphics.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $graphics.CompositingMode = [Drawing.Drawing2D.CompositingMode]::SourceCopy
    $graphics.DrawImage($img, $area)
    $graphics.Dispose()
    $img.Dispose()
    if ($mask -or $sprig) {
        $color = $canvas.LockBits($area, [Drawing.Imaging.ImageLockMode]::ReadWrite,$fmt)
        $pixels = [byte[]]::new(4194304)
        [Runtime.InteropServices.Marshal]::Copy($color.Scan0,$pixels,0,$pixels.Length)
        if ($mask) {
            $ptr = $mask.LockBits($area, [Drawing.Imaging.ImageLockMode]::ReadOnly,$fmt)
            $alpha = [byte[]]::new($pixels.Length)
            [Runtime.InteropServices.Marshal]::Copy($ptr.Scan0,$alpha,0,$alpha.Length)
            for ($k=0; $k -lt $pixels.Length; $k+=4) { $pixels[$k+3] = $alpha[$k] }
            $mask.UnlockBits($ptr)
            $mask.Dispose()
        } else {
            # Transparent RGB must stay close to the needle pigment during
            # unassociated-alpha mip generation to avoid black filaments.
            for ($k=0; $k -lt $pixels.Length; $k+=4) {
                if ($pixels[$k+3] -lt 8) {
                    $pixels[$k]=62; $pixels[$k+1]=117; $pixels[$k+2]=86
                }
            }
        }
        [Runtime.InteropServices.Marshal]::Copy($pixels,0,$color.Scan0,$pixels.Length)
        $canvas.UnlockBits($color)
    }
    $canvas.Save((Join-Path $dest ($name + '_1k.png')), [Drawing.Imaging.ImageFormat]::Png)
    $canvas.Dispose()
}

foreach ($n in 0..2) {
    $leaf = [Drawing.Bitmap]::FromFile((Join-Path $study "needles$n.png"))
    Save-WoodlandMap "needles$n" $leaf $null $true
}
foreach ($kind in 'diff','nor_gl') {
    $file = Join-Path $study ("woodland/knotted_pine_bark_" + $kind + "_2k.jpg")
    Save-WoodlandMap ("knotted_pine_bark_" + $kind) ([Drawing.Bitmap]::FromFile($file))
}
$grass = Join-Path $study "woodland/grass_medium_01/textures"
$color = [Drawing.Bitmap]::FromFile((Join-Path $grass "grass_medium_01_diff_1k.jpg"))
$map = [Drawing.Bitmap]::FromFile((Join-Path $grass "grass_medium_01_alpha_1k.png"))
Save-WoodlandMap "grass_medium_01" $color $map
foreach ($key in 'LeafSet024','LeafSet029') {
    $zip = [IO.Compression.ZipFile]::OpenRead((Join-Path $atlases ($key + '.zip')))
    try {
        $color = Open-LeafMap $zip ($key + '_1K-PNG_Color.png')
        $mask = Open-LeafMap $zip ($key + '_1K-PNG_Opacity.png')
        Save-WoodlandMap $key $color $mask
    } finally { $zip.Dispose() }
}
