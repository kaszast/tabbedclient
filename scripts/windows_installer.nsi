; TabbedClient — NSIS Windows Telepítő Szkript
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "1.11"
!endif

Name "TabbedClient ${VERSION}"
OutFile "..\dist\TabbedClient-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\TabbedClient"
InstallDirRegKey HKCU "Software\TabbedClient" "InstallDir"
RequestExecutionLevel user

!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\TabbedClient.vbs"
!define MUI_FINISHPAGE_RUN_TEXT "TabbedClient indítása most"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Hungarian"
!insertmacro MUI_LANGUAGE "English"

Section "TabbedClient Telepítése" SecMain
  SetOutPath "$INSTDIR"
  File "..\TabbedClient.bat"
  File "..\TabbedClient.vbs"
  File "..\TabbedClient.ps1"
  File /oname=TabbedClient.ico "..\src-tauri\icons\icon.ico"

  SetOutPath "$INSTDIR\desktop"
  File "..\desktop\tabbedclient_windows.py"

  SetOutPath "$INSTDIR\src"
  File /r "..\src\*"

  SetOutPath "$INSTDIR\src-tauri\icons"
  File /r "..\src-tauri\icons\*"

  ; Sablon konfiguráció és felhasználói adatkönyvtár megőrzése
  CreateDirectory "$LOCALAPPDATA\TabbedClient\profiles\default"
  CreateDirectory "$LOCALAPPDATA\TabbedClient\profiles\work"
  CreateDirectory "$LOCALAPPDATA\TabbedClient\profiles\personal"
  IfFileExists "$LOCALAPPDATA\TabbedClient\config.json" +3 0
    SetOutPath "$LOCALAPPDATA\TabbedClient"
    File /oname=config.json "..\data\config.json.template"

  WriteRegStr HKCU "Software\TabbedClient" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" "DisplayName" "TabbedClient"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" "DisplayIcon" "$INSTDIR\TabbedClient.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" "Publisher" "TabbedClient Team"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient" "NoRepair" 1

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\TabbedClient"
  CreateShortcut "$SMPROGRAMS\TabbedClient\TabbedClient.lnk" "$INSTDIR\TabbedClient.vbs" "" "$INSTDIR\TabbedClient.ico"
  CreateShortcut "$SMPROGRAMS\TabbedClient\TabbedClient Eltávolítása.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\TabbedClient.ico"
  CreateShortcut "$DESKTOP\TabbedClient.lnk" "$INSTDIR\TabbedClient.vbs" "" "$INSTDIR\TabbedClient.ico"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\TabbedClient.lnk"
  RMDir /r "$SMPROGRAMS\TabbedClient"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TabbedClient"
  DeleteRegKey HKCU "Software\TabbedClient"
  RMDir /r "$INSTDIR"
SectionEnd
