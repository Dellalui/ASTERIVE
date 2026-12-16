@echo off
setlocal EnableExtensions DisableDelayedExpansion
rem Chain (without CALL) into a private copy before any Git operation.
rem cmd.exe otherwise resumes at a byte offset in the file replaced by pull.
if /i "%~nx0"=="run.cmd" if /i "%~f0"=="%ASTERIVE_ACTIVE_BATCH%" goto :snapshot
set "ROOT=%~dp0"
set "WORK=%~dp0asterive-settings.launch-%RANDOM%-%RANDOM%"
mkdir "%WORK%" || exit /b 1
set "ASTERIVE_ACTIVE_BATCH=%WORK%\run.cmd"
copy /b "%~f0" "%ASTERIVE_ACTIVE_BATCH%" >nul || exit /b 1
"%ASTERIVE_ACTIVE_BATCH%"
exit /b 1

:snapshot
title ASTERIVE - Diagnostic et lancement
set "ENTERED="
rem Handle 9 stays open until the whole launch returns. A stale file is harmless.
(
    call :launch 9>>"%ROOT%asterive-settings.launch.lock"
    if not defined ENTERED goto :busy
    goto :finished
)

:finished
set "RESULT=%errorlevel%"
goto :cleanup

:busy
echo ASTERIVE deja en cours ou dossier inaccessible. Aucun lancement.
set "RESULT=2"

:cleanup
rem Close the batch context before deleting its file. Paths are expanded first.
(goto) 2>nul & del /q "%~f0" & rd "%WORK%" & "%ComSpec%" /d /c exit %RESULT%

:launch
set "ENTERED=1"
set "STEP=Acces au dossier du projet"
echo [1/8] Dossier : "%ROOT%"
cd /d "%ROOT%"
if errorlevel 1 goto :error
set "STEP=Verification de Git"
echo [2/8] Recherche de Git...
where.exe git.exe
if errorlevel 1 goto :error
git.exe --version
if errorlevel 1 goto :error
set "STEP=Verification de Cargo"
echo [3/8] Recherche de Cargo...
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where.exe cargo.exe
if not errorlevel 1 goto :cargo_ready
echo Cargo absent. Installation de Rust stable necessaire.
choice /C ON /N /M "Installer Rust avec Winget ? [O/N] "
if errorlevel 2 goto :cancel
where winget
if errorlevel 1 goto :error
winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements
if errorlevel 1 goto :error
:cargo_ready
cargo.exe --version
if errorlevel 1 goto :error
set "STEP=Verification des outils MSVC"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "VCFOUND="
if exist "%VSWHERE%" for /f "usebackq delims=" %%V in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VCFOUND=%%V"
if defined VCFOUND goto :msvc_ready
where cl >nul 2>&1
if not errorlevel 1 goto :msvc_ready
echo Outils MSVC non detectes. Installation potentiellement volumineuse.
choice /C ON /N /M "Installer Visual Studio Build Tools ? [O/N] "
if errorlevel 2 goto :cancel
where winget
if errorlevel 1 goto :error
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended" --accept-package-agreements --accept-source-agreements
if errorlevel 1 goto :error
:msvc_ready
set "STEP=Verification du depot"
echo [4/8] Etat du depot...
git.exe status --short --branch
if errorlevel 1 goto :error
set "STEP=Selection de main"
echo [5/8] Selection de main...
rem Git can now replace the original launcher without changing this script.
(
    git.exe switch main
    if errorlevel 1 goto :error
    set "STEP=Mise a jour Git"
    echo [6/8] Mise a jour Git...
    git.exe pull --ff-only origin main
    if errorlevel 1 goto :error
    set "STEP=Compilation et lancement Release"
    echo [7/8] Compilation Release, deux taches maximum.
    echo [8/8] Lancement unique apres compilation. Journal : asterive-launch.log
    set "ASTERIVE_BUILD_START="
    for /f "delims=" %%T in ('powershell.exe -NoProfile -Command "[DateTime]::UtcNow.ToString('o')" 2^>nul') do set "ASTERIVE_BUILD_START=%%T"
    cargo.exe run --release --jobs 2 --bin asterive >"asterive-launch.log" 2>&1
    if errorlevel 1 goto :cargo_error
    if not errorlevel 0 goto :cargo_error
    exit /b 0
)

:cancel
echo Installation annulee. Aucun lancement.
pause
exit /b 1

:cargo_error
set "RC=%ERRORLEVEL%"
echo.
type "asterive-launch.log"
echo [Diagnostic] Recherche de blocages Windows Code Integrity...
powershell.exe -NoProfile -File "%ROOT%scripts\diagnostic-windows.ps1"
if errorlevel 1 echo Diagnostic automatique indisponible. Consultez le journal CodeIntegrity/Operational.
goto :report_error

:error
set "RC=%ERRORLEVEL%"
:report_error
echo.
echo ==========================================
echo ECHEC : %STEP%
echo Code de retour : %RC%
echo Dossier courant : "%CD%"
echo Consultez les messages affiches au-dessus.
echo ==========================================
pause
exit /b %RC%
