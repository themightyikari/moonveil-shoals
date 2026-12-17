param([string]$Library)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
foreach($set in 'mossy_stone_wall','medieval_blocks_02','leafy_grass','sparse_grass','forest_floor','stone_floor','rock_wall_10','grass_path_3'){
 foreach($part in "diff","nor_gl"){
 $name=$set+'_'+$part+'_1k'
 $b=[Drawing.Bitmap]::FromFile((Join-Path $Library ($name+'.jpg')))
 try{
 if($b.Width -ne 1024 -or $b.Height -ne 1024){throw "Unexpected size $name"}
 $b.Save((Join-Path $PSScriptRoot ('../assets/islands/'+$name+'.png')),[Drawing.Imaging.ImageFormat]::Png)
 }finally{$b.Dispose()}
 }
}