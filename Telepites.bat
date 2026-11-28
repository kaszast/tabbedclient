@echo off
chcp 65001 >nul
title TabbedClient Telepito
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\install_windows.ps1"
if %ERRORLEVEL% NEQ 0 (
    echo.
    echo Hiba tortent a telepites soran.
    pause
)
