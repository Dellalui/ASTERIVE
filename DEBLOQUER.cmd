@echo off
setlocal EnableExtensions DisableDelayedExpansion
title ASTERIVE - Deblocage Windows

if /i "%~1"=="--help" goto :help
if not "%~1"=="" goto :invalid

echo ==========================================
echo ASTERIVE - Smart App Control
echo ==========================================
echo Le code Windows 4551 peut bloquer les executables generes par Rust.
echo Le journal 3077 avec la politique suivante identifie Smart App Control :
echo 0283ac0f-fff1-49ae-ada1-8a933130cad6
echo.
echo Politiques Windows actuelles (lecture seule) :
where CiTool.exe >nul 2>&1
if errorlevel 1 goto :instructions
CiTool.exe -lp
if errorlevel 1 echo Liste indisponible. Consulter Securite Windows.

:instructions
echo.
echo Sur ton PC personnel de developpement :
echo   1. Ouvrir Securite Windows.
echo   2. Controle des applications et du navigateur.
echo   3. Parametres Smart App Control (Controle intelligent des applications).
echo   4. Si actif, choisir Desactive uniquement si tu acceptes le risque.
echo   5. Relancer LANCER.cmd apres avoir ferme les parametres.
echo.
echo ATTENTION : Windows ne propose pas d'exception pour une seule application.
echo Desactiver cette protection concerne toutes les applications du PC.
echo Selon ta version Windows, sa reactivation peut necessiter une reinitialisation.
echo Laisse Microsoft Defender, SmartScreen et les autres protections actifs.
echo Sur un PC gere par une organisation, contacte son administrateur.
echo Ce script ne modifie ni le registre ni les politiques de securite.
echo.
choice /C ON /N /M "Ouvrir Securite Windows ? [O/N] "
if errorlevel 255 goto :error
if errorlevel 2 goto :cancel
if not errorlevel 1 goto :error
start "" "windowsdefender:"
if errorlevel 1 goto :fallback
exit /b 0

:fallback
echo Ouverture automatique indisponible.
echo Recherche "Securite Windows" dans le menu Demarrer.
pause
exit /b 1

:cancel
echo Annule. Aucun changement de securite.
exit /b 0

:help
echo Utilisation : DEBLOQUER.cmd [--help]
echo Affiche les politiques en lecture seule et ouvre Securite Windows sur confirmation.
echo Ne modifie aucune politique. Relancer LANCER.cmd apres correction manuelle.
exit /b 0

:invalid
echo Argument invalide. Utiliser DEBLOQUER.cmd --help.
exit /b 2

:error
echo Impossible de lire la confirmation. Aucun changement de securite.
pause
exit /b 1
