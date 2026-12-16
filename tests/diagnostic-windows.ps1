$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\..\scripts\diagnostic-windows.ps1" -LibraryOnly
$root = Join-Path $env:SystemDrive 'Users\test user\Asterive'
$now = Get-Date
$since = $now.AddMinutes(-1)
$path = '\Device\HarddiskVolume3\Users\test user\Asterive\target\release\build\ash\out\build_script_build.exe'
function New-TestEvent($id, $time, $message) {
    [pscustomobject]@{ Id = $id; TimeCreated = $time; Message = $message }
}
$events = @(
    (New-TestEvent 3077 $now "cargo.exe attempted to load $path"),
    (New-TestEvent 3033 $now "cargo.exe attempted to load $path"),
    (New-TestEvent 3077 $now '\Device\HarddiskVolume3\Users\test user\Asterive\target\release\asterive.exe'),
    (New-TestEvent 3033 $now 'Brave attempted to load Windhawk.dll'),
    (New-TestEvent 3077 $now ($path -replace 'Asterive\\', 'Asterive-other\')),
    (New-TestEvent 3077 ($since.AddSeconds(-1)) $path),
    (New-TestEvent 3076 $now $path),
    (New-TestEvent 3077 $now '\Device\HarddiskVolume3\Users\test user\Asterive\unrelated.exe')
)
$selected = @(Select-AsteriveBlock -Events $events -ProjectRoot $root -Since $since)
if ($selected.Count -ne 3) { throw "Expected 3 matching events; got $($selected.Count)" }
for ($i = 0; $i -lt 3; $i++) {
    if ($selected[$i] -ne $events[$i]) { throw "Unexpected diagnostic event at index $i" }
}
if (@(Select-AsteriveBlock -Events @() -ProjectRoot $root -Since $since).Count -ne 0) { throw 'Empty events must remain empty' }
Write-Host 'Windows diagnostic: 9 event cases passed.'
