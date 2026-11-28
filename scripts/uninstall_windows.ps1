# TabbedClient — Windows Eltavolito
param(
    [switch]$RemoveUserData
)

$ErrorActionPreference = "Continue"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\TabbedClient"
$UserDataDir = Join-Path $env:LOCALAPPDATA "TabbedClient"

Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
    $_.CommandLine -and ($_.CommandLine -match "tabbedclient_windows\.py" -or $_.CommandLine -match "TabbedClient")
} | ForEach-Object {
    try { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue } catch {}
}

$StartMenuDir = Join-Path ([Environment]::GetFolderPath("Programs")) "TabbedClient"
if (Test-Path $StartMenuDir) {
    Remove-Item $StartMenuDir -Recurse -Force -ErrorAction SilentlyContinue
}

$DesktopLink = Join-Path ([Environment]::GetFolderPath("Desktop")) "TabbedClient.lnk"
if (Test-Path $DesktopLink) {
    Remove-Item $DesktopLink -Force -ErrorAction SilentlyContinue
}

Remove-Item "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" -Recurse -Force -ErrorAction SilentlyContinue

if ($RemoveUserData -and (Test-Path $UserDataDir)) {
    Remove-Item $UserDataDir -Recurse -Force -ErrorAction SilentlyContinue
}

# Programkonyvtar torlese (kesleltetve, ha a script meg ebbol fut)
if (Test-Path $InstallDir) {
    Start-Process cmd.exe -ArgumentList "/c timeout /t 2 /nobreak >nul & rmdir /s /q `"$InstallDir`"" -WindowStyle Hidden
}

Add-Type -AssemblyName PresentationFramework -ErrorAction SilentlyContinue
try {
    [System.Windows.MessageBox]::Show(
        "A TabbedClient eltavolitasa befejezodott.`n(A felhasznaloi fiokok es beallitasok megorzesre kerultek itt: $UserDataDir)",
        "TabbedClient Eltavolito",
        [System.Windows.MessageBoxButton]::OK,
        [System.Windows.MessageBoxImage]::Information
    ) | Out-Null
} catch {}
