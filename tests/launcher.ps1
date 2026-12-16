$ErrorActionPreference = 'Stop'
$root = Join-Path $env:RUNNER_TEMP ("Asterive launch " + [guid]::NewGuid())
New-Item -ItemType Directory -Path $root | Out-Null
Copy-Item .\LANCER.cmd $root
Push-Location $root
try {
    # No real git operation, compiler, installer or GPU in this test.
    Add-Type -OutputType ConsoleApplication -OutputAssembly "$root\git.exe" -TypeDefinition @'
using System;
using System.IO;
using System.Threading;
public class Stub {
    public static int Main(string[] args) {
        if (args.Length > 0 && args[0] == "pull" && File.Exists("replace")) {
            File.WriteAllText("LANCER.cmd", "@echo off\r\necho unexpected > resumed.txt\r\nexit /b 99\r\n");
        }
        if (args.Length > 0 && args[0] == "run") {
            File.AppendAllText("runs.txt", String.Join(" ", args) + Environment.NewLine);
            Console.Error.WriteLine("launch diagnostic");
            for (int i = 0; i < 200 && !File.Exists("done"); i++) Thread.Sleep(100);
            return File.Exists("done") ? 0 : 7;
        }
        return 0;
    }
}
'@
    Copy-Item git.exe cargo.exe
    Copy-Item git.exe cl.exe
    $first = Start-Process cmd.exe -ArgumentList '/d /c LANCER.cmd' -PassThru -NoNewWindow
    # Retain the native process handle so Windows PowerShell can read ExitCode after exit.
    $null = $first.Handle
    for ($i = 0; $i -lt 100 -and !(Test-Path runs.txt); $i++) { Start-Sleep -Milliseconds 100 }
    if (!(Test-Path runs.txt)) { throw 'Launcher did not reach Cargo' }
    cmd.exe /d /c LANCER.cmd
    if ($LASTEXITCODE -ne 2) { throw "Expected busy status 2, got $LASTEXITCODE" }
    New-Item done -ItemType File | Out-Null
    if (!$first.WaitForExit(10000)) { throw 'First launch timed out' }
    if ($first.ExitCode -ne 0) { throw "First launch returned [$($first.ExitCode)]" }
    if (@(Get-Content runs.txt).Count -ne 1) { throw 'Repeated launch' }
    if ((Get-Content asterive-launch.log -Raw) -notmatch 'launch diagnostic') { throw 'Missing log' }
    cmd.exe /d /c LANCER.cmd
    if ($LASTEXITCODE -ne 0 -or @(Get-Content runs.txt).Count -ne 2) { throw 'Restart failed' }
    New-Item replace -ItemType File | Out-Null
    cmd.exe /d /c LANCER.cmd
    if ($LASTEXITCODE -ne 0) { throw "Self-update returned $LASTEXITCODE" }
    if ((Get-Content LANCER.cmd -Raw) -notmatch 'unexpected') { throw 'Replacement not exercised' }
    if (Test-Path resumed.txt) { throw 'Resumed in replaced file' }
    if (@(Get-Content runs.txt).Count -ne 3) { throw 'Expected exactly one launch during update' }
    if (Get-ChildItem -Directory -Filter 'asterive-settings.launch-*') { throw 'Snapshot leaked' }
} finally {
    Pop-Location
}
