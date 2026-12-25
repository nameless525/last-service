# Run the installed program from outside the checkout to detect missing assets.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot\payload.ps1"
Add-Type -AssemblyName System.Drawing
$checks = "$repo\dist\checks"
[void][IO.Directory]::CreateDirectory($checks)
$workDir = Join-Path ([IO.Path]::GetTempPath()) ("Last Service " + [guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($workDir)
function Invoke-GameCheck([string] $Name, [string[]] $Arguments) {
    $env:LAST_SERVICE_LOG = "$checks\$Name.log"
    $p = Start-Process -FilePath "$game\last-service.exe" -WorkingDirectory $workDir -ArgumentList $Arguments -PassThru
    try {
        if (!$p.WaitForExit(360000)) {
            $p.Kill()
            throw "$Name timed out"
        }
        if ($p.ExitCode -ne 0) { throw "$Name failed with code $($p.ExitCode)" }
        $log = Get-Content -Raw -LiteralPath $env:LAST_SERVICE_LOG
        if (!$log.Contains("$game\assets") -or !$log.Contains('Renderer ')) { throw 'Missing renderer or unexpected assets directory' }
        return $log
    } finally {
        if (Test-Path $env:LAST_SERVICE_LOG) { Get-Content -LiteralPath $env:LAST_SERVICE_LOG | Out-Host }
    }
}

$prevLog = $env:LAST_SERVICE_LOG
try {
    $renders = @{}
    for ($i=0; $i -lt 6; $i++) {
        $file = "district-$i.png"
        $optional = if ($i % 2) { '--third-person' } else { '--horde' }
        $null = Invoke-GameCheck "district-$i" @('--capture','--play','--seed','727','--district',"$i",$optional,'--width','960','--height','540','--still','0.8','--out',$file)
        Move-Item -LiteralPath "$workDir\$file" -Destination "$checks\$file" -Force
        $hash = (Get-FileHash -LiteralPath "$checks\$file").Hash
        if ($renders.ContainsKey($hash)) { throw "Duplicate scene $i" }
        $renders[$hash] = $i
        $image = [System.Drawing.Bitmap]::new("$checks\$file")
        try {
            if ($image.Width -ne 960 -or $image.Height -ne 540) { throw "Invalid $file dimensions" }
            $lit = 0
            $palette = @{}
            for ($y=85; $y -lt 455; $y+=5) {
                for ($x=120; $x -lt 840; $x+=5) {
                    $px = $image.GetPixel($x,$y)
                    $palette[$px.ToArgb()] = 1
                    if (([int]$px.R + $px.G + $px.B) -gt 72) { $lit++ }
                }
            }
            if ($lit -lt 100 -or $palette.Count -lt 200) { throw "Empty or corrupt scene in $file" }
            Write-Host "$file passed with $($palette.Count) sampled colors"
        } finally { $image.Dispose() }
    }
    foreach ($mode in @('escape', 'horde')) {
        $buttons = @('--smoke','--controls','--silent','--compact')
        if ($mode -eq 'horde') { $buttons += @('--district','5','--horde') }
        $log = Invoke-GameCheck $mode $buttons
        foreach ($expected in @('Decoded 105 audio files','Camera toggle and return [true, true]','jump, dash, map [true, true, true]','Control check: Play','Presented 120 frames')) {
            if (!$log.Contains($expected)) { throw "$mode missing $expected" }
        }
    }
} finally {
    $env:LAST_SERVICE_LOG = $prevLog
    Remove-Item -LiteralPath $workDir -Recurse -Force
}
