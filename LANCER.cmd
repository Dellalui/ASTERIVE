@echo off
setlocal EnableExtensions DisableDelayedExpansion
title ASTERIVE - Diagnostic et lancement
set "STEP=Acces au dossier du projet"
echo [1/8] Dossier : "%~dp0"
cd /d "%~dp0"
if errorlevel 1 goto :error
set "STEP=Verification de Git"
echo [2/8] Recherche de Git...
where git
if errorlevel 1 goto :error
git --version
if errorlevel 1 goto :error
set "STEP=Verification de Cargo"
echo [3/8] Recherche de Cargo...
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where cargo
if not errorlevel 1 goto :cargo_ready
echo Cargo absent. Installation de Rust stable necessaire.
choice /C ON /N /M "Installer Rust avec Winget ? [O/N] "
if errorlevel 2 goto :cancel
where winget
if errorlevel 1 goto :error
winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements
if errorlevel 1 goto :error
:cargo_ready
cargo --version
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
git status --short --branch
if errorlevel 1 goto :error
set "STEP=Selection de main"
echo [5/8] Selection de main...
git switch main
if errorlevel 1 goto :error
set "STEP=Mise a jour Git"
echo [6/8] Mise a jour Git...
git pull --ff-only origin main
if errorlevel 1 goto :error
set "STEP=Compilation Release"
echo [7/8] Compilation Release...
set "ASTERIVE_BUILD_START="
for /f "delims=" %%T in ('powershell.exe -NoProfile -Command "[DateTime]::UtcNow.ToString('o')" 2^>nul') do set "ASTERIVE_BUILD_START=%%T"
cargo build --release --bin asterive
if errorlevel 1 goto :cargo_error
set "STEP=Lancement ASTERIVE"
echo [8/8] Lancement ASTERIVE...
cargo run --release --bin asterive
if errorlevel 1 goto :cargo_error
exit /b 0

:cancel
echo Installation annulee. Aucun lancement.
pause
exit /b 1

:cargo_error
set "RC=%ERRORLEVEL%"
echo.
echo [Diagnostic] Recherche de blocages Windows Code Integrity...
powershell.exe -NoProfile -File "%~dp0scripts\diagnostic-windows.ps1"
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
