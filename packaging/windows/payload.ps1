# Mirror the runtime files in tools/bundle. Leave source artwork and trailer audio out.
$repo = (Resolve-Path "$PSScriptRoot\..\..").Path
$setup = "$repo\dist\Last-Service-Windows-x64.exe"
$game = "$env:LOCALAPPDATA\Programs\Last Service"
$appKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\dev.sapphire.lastservice'
$payload = [ordered]@{
    'last-service.exe'     = "$repo\target\release\last-service.exe"
    'LastService.ico'      = "$PSScriptRoot\LastService.ico"
    'Sapphire-LICENSE.txt' = "$repo\sapphire\LICENSE"
    'assets\art\title.png' = "$repo\assets\art\title.png"
    'assets\fonts\type.png'= "$repo\assets\fonts\type.png"
}
$clips = @(
    'shotgun pistol click reload boom growl dash pickup rain combat knocks order exhale impact carrier clasp splatter' -split ' '
    'land armor launch warning carbine rifle smg magnum stalk howling dread' -split ' '
    0..57 | ForEach-Object { 'foe{0:D2}' -f $_ }
    48..57 | ForEach-Object { "attack$_" }
    1..5 | ForEach-Object { "combat$_" }
    0..5 | ForEach-Object { "incident$_" }
)
foreach ($clip in $clips) {
    $path = "assets\audio\$clip.wav"
    $payload[$path] = "$repo\$path"
}
$version = (Select-String -LiteralPath "$repo\Cargo.toml" -Pattern '^version\s*=\s*"(\d+\.\d+\.\d+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value
