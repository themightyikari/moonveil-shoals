[CmdletBinding()]
param(
  [Parameter(Mandatory=$true)][string]$Executable,
  [Parameter(Mandatory=$true)][string]$OutputDirectory,
  [uint64[]]$Seeds=@(405,2036,693417)
)
# The game runs the same warm-up, visibility checks and simulation clock
# for both submissions. Timing a PNG readback would distort frame rates.
$ErrorActionPreference='Stop'
$exe=(Get-Item -LiteralPath $Executable).FullName
$root=[IO.Path]::GetFullPath($OutputDirectory)
$old=$env:MOONVEIL_WORLD_DIR
$totals=[Collections.Generic.List[object]]::new()
try {
  foreach($seed in $Seeds) {
    $dir=Join-Path $root ("seed-"+$seed)
    if(Test-Path -LiteralPath $dir){throw "Output already exists at $dir"}
    [void][IO.Directory]::CreateDirectory($dir)
    $env:MOONVEIL_WORLD_DIR=Join-Path $dir 'worlds'
    $proc=Start-Process -FilePath $exe -ArgumentList "--island-review --seed $seed --detail-study" -Wait -PassThru -WindowStyle Hidden -WorkingDirectory $dir -RedirectStandardError (Join-Path $dir 'review.log') -RedirectStandardOutput (Join-Path $dir 'stdout.log')
    if($proc.ExitCode){throw "Capture failed for seed $seed. See $dir\review.log"}
    $rows=Import-Csv -LiteralPath (Join-Path $dir 'lod.csv')
    foreach($name in 'land0','land1','land2','land3','land4','land5','cave0','cave1','cave4','cave7','cave8','cave11','reef0','reef1','reef2','reef3','reef4','reef5','reef6') {
      if($name -notin $rows.view){throw "Missing $seed $name"}
    }
    foreach($row in $rows) {
      foreach($suffix in 'source','selected') {
        $image=Join-Path $dir ($row.view+'-'+$suffix+'.png')
        if((Get-Item -LiteralPath $image).Length -le 24){throw "Empty frame $image"}
      }
      $full=[int64]$row.full_indices_triangles + [int64]$row.animal_full
      $auto=[int64]$row.selected_triangles + [int64]$row.animal_selected
      if($full -le 0 -or $auto -le 0){throw "Empty draw at $seed $($row.view)"}
      $totals.Add([pscustomobject]@{seed=$seed;view=$row.view;full=$full;automatic=$auto;changed_percent=$row.changed_percent;mean_error_255=$row.mean_error_255})
    }
  }
  $totals|Export-Csv -NoTypeInformation -Encoding UTF8 -LiteralPath (Join-Path $root 'totals.csv')
  $full=($totals|Measure-Object -Property full -Sum).Sum
  $auto=($totals|Measure-Object -Property automatic -Sum).Sum
  [pscustomobject]@{views=$totals.Count;reduction_percent=[Math]::Round(100*(1-$auto/$full),2);sha256=(Get-FileHash -LiteralPath $exe).Hash}
} finally {
  $env:MOONVEIL_WORLD_DIR=$old
}
