Unicode true
!include "MUI2.nsh"
!include "StrFunc.nsh"
${Using:StrFunc} StrStr
${Using:StrFunc} UnStrRep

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
  Call AddUserPath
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

Function AddUserPath
  ReadRegStr $0 HKCU "Environment" "Path"
  StrCpy $1 ";$0;"
  ${StrStr} $2 $1 ";$INSTDIR;"
  StrCmp $2 "" 0 path_done
  StrCmp $0 "" path_empty
  WriteRegExpandStr HKCU "Environment" "Path" "$INSTDIR;$0"
  Goto path_broadcast
path_empty:
  WriteRegExpandStr HKCU "Environment" "Path" "$INSTDIR"
path_broadcast:
  System::Call 'user32::SendMessageTimeoutW(p 0xffff, i 0x001A, p 0, w "Environment", i 0x0002, i 5000, *p .r2)'
path_done:
FunctionEnd

Section "Uninstall"
  SetShellVarContext current
  Call un.RemoveUserPath
  Delete "$SMPROGRAMS\WW\WW Command Prompt.lnk"
  Delete "$SMPROGRAMS\WW\List Installed Modules.lnk"
  Delete "$SMPROGRAMS\WW\Read WW README.lnk"
  RMDir "$SMPROGRAMS\WW"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\WW"
  DeleteRegKey HKCU "Software\WW"
  RMDir /r "$INSTDIR"
SectionEnd

Function un.RemoveUserPath
  ReadRegStr $0 HKCU "Environment" "Path"
  StrCmp $0 "" path_remove_done
  StrCmp $0 "$INSTDIR" path_remove_value
  ${UnStrRep} $1 "$0" "$INSTDIR;" ""
  ${UnStrRep} $0 "$1" ";$INSTDIR" ""
  StrCmp $0 "" path_remove_value
  WriteRegExpandStr HKCU "Environment" "Path" "$0"
  Goto path_remove_broadcast
path_remove_value:
  DeleteRegValue HKCU "Environment" "Path"
path_remove_broadcast:
  System::Call 'user32::SendMessageTimeoutW(p 0xffff, i 0x001A, p 0, w "Environment", i 0x0002, i 5000, *p .r2)'
path_remove_done:
FunctionEnd
