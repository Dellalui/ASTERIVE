@echo off
setlocal EnableExtensions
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
where cargo
if errorlevel 1 goto :error
cargo --version
if errorlevel 1 goto :error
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
cargo build --release --bin asterive
if errorlevel 1 goto :error
set "STEP=Lancement ASTERIVE"
echo [8/8] Lancement ASTERIVE...
cargo run --release --bin asterive
if errorlevel 1 goto :error
exit /b 0

:error
set "RC=%ERRORLEVEL%"
echo.
echo ==========================================
echo ECHEC : %STEP%
echo Code de retour : %RC%
echo Dossier courant : "%CD%"
echo Consultez les messages affiches au-dessus.
echo ==========================================
pause
exit /b %RC%
