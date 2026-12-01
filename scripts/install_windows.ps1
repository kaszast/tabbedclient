# TabbedClient — Windows Telepito (Rendszergazdai jogosultsag nelkul, felhasznaloi profilba)
param(
    [switch]$Silent
)

$ErrorActionPreference = "Stop"
$SourceDir = Split-Path -Parent $PSScriptRoot
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\TabbedClient"
$UserDataDir = Join-Path $env:LOCALAPPDATA "TabbedClient"
$Version = "1.17"

$PkgJson = Join-Path $SourceDir "package.json"
if (Test-Path $PkgJson) {
    try {
        $ParsedPkg = Get-Content $PkgJson -Raw -Encoding UTF8 | ConvertFrom-Json
        if ($ParsedPkg.version) { $Version = [string]$ParsedPkg.version }
    } catch {}
}

Write-Host "TabbedClient v$Version telepitese ide: $InstallDir ..." -ForegroundColor Cyan

# Futo peldanyok biztonsagos leallitasa frissiteskor
Get-CimInstance Win32_Process -ErrorAction SilentlyContinue | Where-Object {
    $_.CommandLine -and ($_.CommandLine -match "tabbedclient_windows\.py" -or $_.CommandLine -match "TabbedClient")
} | ForEach-Object {
    try { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue } catch {}
}

# Telepitesi konyvtar letrehozasa es fajlok masolasa
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $InstallDir "desktop") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $InstallDir "scripts") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $InstallDir "data") | Out-Null

foreach ($f in @("TabbedClient.bat", "TabbedClient.vbs", "TabbedClient.ps1", "TabbedClient.ico", "Uninstall_TabbedClient.bat", "package.json")) {
    $src = Join-Path $SourceDir $f
    if (Test-Path $src) {
        Copy-Item $src (Join-Path $InstallDir $f) -Force
    }
}

$WinPy = Join-Path $SourceDir "desktop\tabbedclient_windows.py"
if (Test-Path $WinPy) {
    Copy-Item $WinPy (Join-Path $InstallDir "desktop\tabbedclient_windows.py") -Force
}

$UninstPs = Join-Path $SourceDir "scripts\uninstall_windows.ps1"
if (Test-Path $UninstPs) {
    Copy-Item $UninstPs (Join-Path $InstallDir "scripts\uninstall_windows.ps1") -Force
}

foreach ($dirName in @("src", "src-tauri\icons")) {
    $srcSub = Join-Path $SourceDir $dirName
    $dstSub = Join-Path $InstallDir $dirName
    if (Test-Path $srcSub) {
        if (Test-Path $dstSub) { Remove-Item $dstSub -Recurse -Force }
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $dstSub) | Out-Null
        Copy-Item $srcSub $dstSub -Recurse -Force
    }
}

$TplCfg = Join-Path $SourceDir "data\config.json.template"
if (-not (Test-Path $TplCfg)) {
    $TplCfg = Join-Path $SourceDir "data\config.json"
}
if (Test-Path $TplCfg) {
    Copy-Item $TplCfg (Join-Path $InstallDir "data\config.json.template") -Force
}

# Felhasznaloi adatkonyvtar (%LOCALAPPDATA%\TabbedClient) megorzese
New-Item -ItemType Directory -Force -Path (Join-Path $UserDataDir "profiles\default") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $UserDataDir "profiles\work") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $UserDataDir "profiles\personal") | Out-Null

$UserConfig = Join-Path $UserDataDir "config.json"
if ((-not (Test-Path $UserConfig)) -and (Test-Path $TplCfg)) {
    Copy-Item $TplCfg $UserConfig -Force
}

# Start Menu es Asztal parancsikonok letrehozasa Bento ikonnal
$WshShell = New-Object -ComObject WScript.Shell
$IconPath = Join-Path $InstallDir "TabbedClient.ico"
$TargetVbs = Join-Path $InstallDir "TabbedClient.vbs"

$StartMenuDir = Join-Path ([Environment]::GetFolderPath("Programs")) "TabbedClient"
New-Item -ItemType Directory -Force -Path $StartMenuDir | Out-Null

$SmLink = $WshShell.CreateShortcut((Join-Path $StartMenuDir "TabbedClient.lnk"))
$SmLink.TargetPath = $TargetVbs
$SmLink.WorkingDirectory = $InstallDir
$SmLink.IconLocation = $IconPath
$SmLink.Description = "TabbedClient v$Version"
$SmLink.Save()

$SmUninst = $WshShell.CreateShortcut((Join-Path $StartMenuDir "TabbedClient eltavolitasa.lnk"))
$SmUninst.TargetPath = (Join-Path $InstallDir "Uninstall_TabbedClient.bat")
$SmUninst.WorkingDirectory = $InstallDir
$SmUninst.IconLocation = $IconPath
$SmUninst.Description = "TabbedClient eltavolitasa"
$SmUninst.Save()

$DesktopDir = [Environment]::GetFolderPath("Desktop")
if ($DesktopDir -and (Test-Path $DesktopDir)) {
    $DeskLink = $WshShell.CreateShortcut((Join-Path $DesktopDir "TabbedClient.lnk"))
    $DeskLink.TargetPath = $TargetVbs
    $DeskLink.WorkingDirectory = $InstallDir
    $DeskLink.IconLocation = $IconPath
    $DeskLink.Description = "TabbedClient v$Version"
    $DeskLink.Save()
}

# Windows Telepitett alkalmazasok (Add/Remove Programs) bejegyzes
$RegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient"
New-Item -Path $RegPath -Force | Out-Null
Set-ItemProperty -Path $RegPath -Name "DisplayName" -Value "TabbedClient"
Set-ItemProperty -Path $RegPath -Name "DisplayVersion" -Value $Version
Set-ItemProperty -Path $RegPath -Name "Publisher" -Value "TabbedClient Team"
Set-ItemProperty -Path $RegPath -Name "DisplayIcon" -Value $IconPath
Set-ItemProperty -Path $RegPath -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $RegPath -Name "UninstallString" -Value "`"$(Join-Path $InstallDir 'Uninstall_TabbedClient.bat')`""
Set-ItemProperty -Path $RegPath -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $RegPath -Name "NoRepair" -Value 1 -Type DWord

Write-Host "A TabbedClient v$Version sikeresen telepult!" -ForegroundColor Green

if (-not $Silent) {
    Add-Type -AssemblyName PresentationFramework -ErrorAction SilentlyContinue
    try {
        $Ans = [System.Windows.MessageBox]::Show(
            "A TabbedClient v$Version sikeresen telepult!`nStart Menu es Asztal parancsikon letrehozva.`n`nElinditsam most a programot?",
            "TabbedClient Telepito",
            [System.Windows.MessageBoxButton]::YesNo,
            [System.Windows.MessageBoxImage]::Information
        )
        if ($Ans -eq [System.Windows.MessageBoxResult]::Yes) {
            Start-Process $TargetVbs -WorkingDirectory $InstallDir
        }
    } catch {
        Start-Process $TargetVbs -WorkingDirectory $InstallDir
    }
}
