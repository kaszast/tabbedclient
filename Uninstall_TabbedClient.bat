@echo off
chcp 65001 >nul
title TabbedClient Eltavolito
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\uninstall_windows.ps1"
