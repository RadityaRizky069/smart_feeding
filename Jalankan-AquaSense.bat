@echo off
setlocal EnableExtensions DisableDelayedExpansion
title AquaSense - ThingSpeak
pushd "%~dp0" || exit /b 1
set "PATH=%PATH%;%USERPROFILE%\.cargo\bin"
powershell.exe -NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File "scripts\Start-AquaSense.ps1"
set "result=%ERRORLEVEL%"
popd
if not "%result%"=="0" pause
exit /b %result%
