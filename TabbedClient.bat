@echo off
REM TabbedClient — Windows Indító Script
title TabbedClient
cd /d "%~dp0"

where py >nul 2>nul
if %ERRORLEVEL% EQU 0 (
    py -3 desktop\tabbedclient_windows.py %*
    goto :eof
)

where python >nul 2>nul
if %ERRORLEVEL% EQU 0 (
    python desktop\tabbedclient_windows.py %*
    goto :eof
)

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0TabbedClient.ps1"
