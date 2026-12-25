# Use a clean Windows test account. Run the installed game's smoke test between phases.
param([Parameter(Mandatory)][ValidateSet('Install','Uninstall')][string]$Phase)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot\payload.ps1"

$links = 'Programs','DesktopDirectory' | ForEach-Object {
    Join-Path ([Environment]::GetFolderPath($_)) 'Last Service.lnk'
}
$uninstaller = "$game\Uninstall.exe"
$save = "$env:APPDATA\Sapphire\Last Service"
$marker = "$save\setup-verification.txt"
$owned = @($game, "$game.previous", "$game.installing", $appKey) + $links

function Assert-Absent($paths) {
    foreach ($path in $paths) {
        if (Test-Path -LiteralPath $path) { throw "Unexpected existing path: $path" }
    }
}
function Invoke-SilentSetup($exe) {
    $process = Start-Process -FilePath $exe -ArgumentList '/S' -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "$exe failed with exit code $($process.ExitCode)" }
}
function Assert-Installed {
    foreach ($path in $payload.Keys) {
        $expected = (Get-FileHash -LiteralPath $payload[$path]).Hash
        if ((Get-FileHash -LiteralPath "$game\$path").Hash -ne $expected) { throw "Hash mismatch: $path" }
    }
    $entry = Get-ItemProperty -LiteralPath $appKey
    if ($entry.DisplayVersion -ne $version -or $entry.InstallLocation -ne $game -or
        $entry.UninstallString -ne ('"' + $uninstaller + '"') -or !(Test-Path -LiteralPath $uninstaller)) {
        throw 'Incorrect uninstall registration.'
    }
    $shell = New-Object -ComObject WScript.Shell
    foreach ($path in $links) {
        $link = $shell.CreateShortcut($path)
        if ($link.TargetPath -ne "$game\last-service.exe" -or $link.WorkingDirectory -ne $game -or
            $link.IconLocation.Split(',')[0] -ne "$game\LastService.ico") { throw "Incorrect shortcut: $path" }
    }
    Assert-Absent @("$game.previous", "$game.installing")
    Write-Host "Verified $($payload.Count) game files, both shortcuts and Windows uninstall registration."
}

if ($Phase -eq 'Install') {
    Assert-Absent ($owned + @($marker))
    Invoke-SilentSetup $setup
    Assert-Installed
    [void][IO.Directory]::CreateDirectory($save)
    Set-Content -LiteralPath $marker -Value $setup
    Set-Content -LiteralPath "$game\Sapphire-LICENSE.txt" -Value 'Test repair'
    Invoke-SilentSetup $setup
    Assert-Installed
} else {
    if ((Get-Content -LiteralPath $marker) -ne $setup) { throw 'Missing verification install.' }
    Assert-Installed
    Invoke-SilentSetup $uninstaller
    Assert-Absent $owned
}
if ((Get-Content -LiteralPath $marker) -ne $setup) { throw 'Save data did not survive.' }
if ($Phase -eq 'Uninstall') { Remove-Item -LiteralPath $marker }
Write-Host "$Phase passed. Save data was retained."
