@echo off
setlocal
cd /d "%~dp0" || goto :error
title ASTERIVE - Mise a jour et lancement
where git >nul 2>&1 || goto :error
where cargo >nul 2>&1 || goto :error
echo [1/2] Mise a jour Git...
git switch main || goto :error
git pull --ff-only origin main || goto :error
echo [2/2] Compilation et lancement...
cargo run --release --bin asterive || goto :error
exit /b 0

:error
echo.
echo Echec. Verifiez les messages ci-dessus et la disponibilite de Git et Cargo.
pause
exit /b 1
