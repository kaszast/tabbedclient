# TabbedClient — Windows PowerShell Indito
Set-Location -Path $PSScriptRoot

if (Get-Command py -ErrorAction SilentlyContinue) {
    py -3 desktop/tabbedclient_windows.py
    exit 0
}

if (Get-Command python -ErrorAction SilentlyContinue) {
    python desktop/tabbedclient_windows.py
    exit 0
}

$edgeCandidates = @(
    "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe",
    "${env:ProgramFiles}\Microsoft\Edge\Application\msedge.exe",
    "${env:LocalAppData}\Microsoft\Edge\Application\msedge.exe",
    "${env:ProgramFiles}\Google\Chrome\Application\chrome.exe"
)

$edgePath = $edgeCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
$userDataRoot = Join-Path $env:LOCALAPPDATA "TabbedClient"
$defaultProfile = Join-Path $userDataRoot "profiles\default"
New-Item -ItemType Directory -Force -Path $defaultProfile | Out-Null

if ($edgePath) {
    $welcomeUrl = "file:///" + ($PSScriptRoot -replace '\\', '/') + "/src/welcome.html"
    Start-Process $edgePath -ArgumentList "--app=$welcomeUrl", "--user-data-dir=$defaultProfile", "--no-first-run", "--window-size=1120,760"
} else {
    Start-Process (Join-Path $PSScriptRoot "src\welcome.html")
}
