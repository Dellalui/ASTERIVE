param([switch]$LibraryOnly)

function Select-AsteriveBlock {
    param([object[]]$Events, [string]$ProjectRoot, [datetime]$Since)
    # Event messages contain NT device paths rather than drive letters.
    $root = ([IO.Path]::GetFullPath($ProjectRoot) -replace '^[A-Za-z]:', '').TrimEnd('\') + '\'
    foreach ($event in $Events) {
        if ($event.Id -notin @(3033, 3077) -or $event.TimeCreated -lt $Since) { continue }
        $message = [string]$event.Message
        if ($message.IndexOf($root, [StringComparison]::OrdinalIgnoreCase) -lt 0) { continue }
        if ($message -notmatch '\\(?:build_script_build|asterive)\.exe\b') { continue }
        $event
    }
}

if ($LibraryOnly) { return }

$since = (Get-Date).AddMinutes(-15)
if ($env:ASTERIVE_BUILD_START) {
    try {
        $since = [datetime]::Parse($env:ASTERIVE_BUILD_START, [Globalization.CultureInfo]::InvariantCulture, [Globalization.DateTimeStyles]::RoundtripKind).ToLocalTime()
    } catch {
        Write-Host "Heure de debut indisponible : recherche sur les 15 dernieres minutes."
    }
} else {
    Write-Host "Heure de debut indisponible : recherche sur les 15 dernieres minutes."
}

try {
    $events = @(Get-WinEvent -FilterHashtable @{
        LogName = 'Microsoft-Windows-CodeIntegrity/Operational'
        Id = @(3033, 3077)
        StartTime = $since
    } -ErrorAction Stop)
} catch {
    if ($_.FullyQualifiedErrorId -like 'NoMatchingEventsFound*') {
        $events = @()
    } else {
        Write-Host "Journal Code Integrity inaccessible : $($_.Exception.Message)"
        exit 1
    }
}

$projectRoot = Split-Path -Parent $PSScriptRoot
$matchesFound = @(Select-AsteriveBlock -Events $events -ProjectRoot $projectRoot -Since $since)
if ($matchesFound.Count -eq 0) {
    Write-Host 'Aucun blocage Code Integrity correspondant au projet detecte.'
    Write-Host 'Consultez la sortie Cargo. Un autre blocage ou un dossier cible externe reste possible.'
    exit 0
}

if (@($matchesFound | Where-Object Id -eq 3077).Count -gt 0) {
    Write-Host 'BLOCAGE WINDOWS CONFIRME : une politique App Control interdit un executable du projet.'
} else {
    Write-Host 'Blocage de signature Code Integrity detecte (3033) ; politique exacte a confirmer.'
}
$matchesFound | Select-Object -First 8 TimeCreated, Id, Message | Format-List | Out-Host
if (@($matchesFound | Where-Object { $_.Id -eq 3077 -and $_.Message -match '0283ac0f-fff1-49ae-ada1-8a933130cad6' }).Count -gt 0) {
    Write-Host 'Smart App Control (VerifiedAndReputableDesktop) identifie. Utiliser DEBLOQUER.cmd.'
}
Write-Host 'Reinstaller Cargo ne resout pas ce blocage.'
Write-Host 'Aucune politique de securite ne sera modifiee.'
Write-Host 'Politiques actives (CiTool -lp, lecture seule) :'
if (Get-Command CiTool.exe -ErrorAction SilentlyContinue) {
    & CiTool.exe -lp
    if ($LASTEXITCODE -ne 0) { Write-Host 'Liste indisponible. Relancer CiTool.exe -lp dans un terminal administrateur.' }
} else {
    Write-Host 'CiTool indisponible sur cette version de Windows.'
}
Write-Host 'Faire verifier la politique et autoriser une chaine de compilation approuvee par son administrateur.'
exit 0
