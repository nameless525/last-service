# Run with PowerShell after cargo build --locked --release on Windows x64.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot\payload.ps1"

$compiler = Get-Command makensis.exe -ErrorAction SilentlyContinue
if ($compiler) {
    $nsis = $compiler.Source
} else {
    $nsis = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'NSIS\makensis.exe'
}
if (!(Test-Path -LiteralPath $nsis)) { throw 'Install NSIS 3 or add makensis.exe to PATH.' }

$reader = [IO.BinaryReader]::new([IO.File]::OpenRead($payload['last-service.exe']))
try {
    $reader.BaseStream.Position = 0x3c
    $reader.BaseStream.Position = $reader.ReadUInt32()
    if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
        throw 'Expected a Windows x64 release executable.'
    }
} finally {
    $reader.Dispose()
}

# This unique staging directory also keeps unrelated files out of repeated builds.
$work = Join-Path "$repo\target" ("setup-" + [guid]::NewGuid().ToString('N'))
$stage = "$work\payload"
try {
    $bytes = 0
    $removals = foreach ($path in $payload.Keys) {
        $file = Get-Item -LiteralPath $payload[$path]
        if (!$file.Length) { throw "Empty game file: $file" }
        $bytes += $file.Length
        $dest = "$stage\$path"
        [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($dest))
        Copy-Item -LiteralPath $file.FullName -Destination $dest
        'Delete "$INSTDIR\' + $path + '"'
    }
    Set-Content -LiteralPath "$work\remove.nsh" -Value $removals -Encoding ascii
    $kb = [math]::Ceiling($bytes / 1KB)
    & $nsis /V3 /WX "/DVERSION=$version" "/DSIZE_KB=$kb" "/DWORK=$work" "$PSScriptRoot\setup.nsi"
    if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE." }
    [void][IO.Directory]::CreateDirectory("$repo\dist")
    Copy-Item -LiteralPath "$work\Last-Service-Windows-x64.exe" -Destination $setup -Force
    Get-FileHash -LiteralPath $setup -Algorithm SHA256 | Format-List
} finally {
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
