Unicode true
!include "MUI2.nsh"

!define APP_NAME "WW Language"
!define APP_VERSION "0.1.0"
!define REPO ".."

Name "${APP_NAME} ${APP_VERSION}"
OutFile "${REPO}\dist\WW-Setup-${APP_VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\WW"
InstallDirRegKey HKCU "Software\WW" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUnInstDetails show

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "WW compiler and package manager" SEC_TOOLS
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /oname=wwc.exe "${REPO}\target\release\wwc.exe"
  File /oname=wwpm.exe "${REPO}\target\release\wwpm.exe"
  File /oname=wwcmd.cmd "${REPO}\installer\wwcmd.cmd"
  File /oname=README.md "${REPO}\README.md"

  WriteRegStr HKCU "Software\WW" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WW" "DisplayName" "${APP_NAME} ${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WW" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WW" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WW" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\WW"
  CreateShortCut "$SMPROGRAMS\WW\WW Command Prompt.lnk" "$INSTDIR\wwcmd.cmd"
  CreateShortCut "$SMPROGRAMS\WW\List Installed Modules.lnk" "$INSTDIR\wwpm.exe" "-Q"
  CreateShortCut "$SMPROGRAMS\WW\Read WW README.lnk" "$SYSDIR\notepad.exe" '"$INSTDIR\README.md"'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\WW\WW Command Prompt.lnk"
  Delete "$SMPROGRAMS\WW\List Installed Modules.lnk"
  Delete "$SMPROGRAMS\WW\Read WW README.lnk"
  RMDir "$SMPROGRAMS\WW"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WW"
  DeleteRegKey HKCU "Software\WW"
  RMDir /r "$INSTDIR"
SectionEnd
