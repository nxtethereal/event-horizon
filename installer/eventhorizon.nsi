; Event Horizon installer. Build:  makensis -DVERSION=2.3.1 installer/eventhorizon.nsi
; Puts the program in Program Files with a Start Menu shortcut and an entry in Installed apps. Nothing else:
; no service, no start-up entry, no scheduled task. Settings, logs and undo journals live in ProgramData\EventHorizon
; and are left alone by an update.
Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"

!ifndef VERSION
  !define VERSION "2.3.1"
!endif
!define APP "Event Horizon"
!define EXE "EventHorizon.exe"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\EventHorizon"

Name "${APP}"
OutFile "..\dist\EventHorizon-Setup.exe"
InstallDir "$PROGRAMFILES64\Event Horizon"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
ManifestDPIAware true
ShowInstDetails nevershow
ShowUninstDetails nevershow
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "EtherealAim"
VIAddVersionKey "LegalCopyright" "(c) EtherealAim. AGPL-3.0-or-later."

!define MUI_ICON "..\assets\app.ico"
!define MUI_UNICON "..\assets\app.ico"
!define MUI_ABORTWARNING
!define MUI_LICENSEPAGE_TEXT_TOP "Event Horizon is free, open-source software under the GNU Affero General Public License."
!define MUI_LICENSEPAGE_TEXT_BOTTOM "You do not have to accept this licence to use the program: it covers copying, changing and sharing it. Click Next to continue."
!define MUI_LICENSEPAGE_BUTTON "$(^NextBtn)"
!insertmacro MUI_PAGE_LICENSE "..\dist\LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Open ${APP}"
!insertmacro MUI_PAGE_FINISH

!define MUI_UNCONFIRMPAGE_TEXT_TOP "This removes the program. It does not put Windows settings back: if you want Windows as it was, cancel, open Event Horizon and use Home > Restore first."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var Update

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "${APP} needs 64-bit Windows 10 or 11." /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
  ; an update goes where the program already is (the entry is kept in the 64-bit view, which InstallDirRegKey does not read)
  ReadRegStr $R3 HKLM "${UNKEY}" "InstallLocation"
  ${If} $R3 != ""
    StrCpy $INSTDIR $R3
  ${EndIf}
  StrCpy $Update 0
  ; started by the app's own updater: no pages, and the app is opened again afterwards
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/UPDATE" $R1
  ${IfNot} ${Errors}
    StrCpy $Update 1
    SetSilent silent
  ${EndIf}
FunctionEnd

Section "Install"
  SetRegView 64
  SetShellVarContext all
  SetOutPath "$INSTDIR"
  ; an update starts while the app is still closing: wait for it to let go of its file (ten seconds at most)
  StrCpy $R2 0
  wait_for_app:
    ClearErrors
    Delete "$INSTDIR\${EXE}"
    ${If} ${Errors}
      IntOp $R2 $R2 + 1
      ${If} $R2 < 40
        Sleep 250
        Goto wait_for_app
      ${EndIf}
      MessageBox MB_ICONEXCLAMATION|MB_OK "${APP} is still open. Close it, then press OK." /SD IDOK
      ClearErrors
      Delete "$INSTDIR\${EXE}"
      ${If} ${Errors}
        Abort "${APP} is still running, so it could not be replaced. Nothing was changed."
      ${EndIf}
    ${EndIf}
  File "..\target\x86_64-pc-windows-gnu\release\${EXE}"
  File "..\dist\WebView2Loader.dll"
  File "..\dist\LICENSE.txt"
  File "..\dist\THIRD-PARTY-NOTICES.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}"

  WriteRegStr HKLM "${UNKEY}" "DisplayName" "${APP}"
  WriteRegStr HKLM "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNKEY}" "Publisher" "EtherealAim"
  WriteRegStr HKLM "${UNKEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKLM "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegStr HKLM "${UNKEY}" "URLInfoAbout" "https://github.com/nxtethereal/event-horizon"
  WriteRegDWORD HKLM "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKLM "${UNKEY}" "EstimatedSize" "$0"
SectionEnd

Function .onInstSuccess
  ${If} $Update == 1
    Exec '"$INSTDIR\${EXE}" --updated'
  ${EndIf}
FunctionEnd

Function un.onInit
  SetRegView 64
FunctionEnd

Section "Uninstall"
  SetRegView 64
  SetShellVarContext all
  ; the file cannot be deleted while the app is open: ask, rather than leave half of it behind
  try_again:
    ClearErrors
    Delete "$INSTDIR\${EXE}"
    ${If} ${Errors}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${APP} is still open. Close it, then press Retry." /SD IDCANCEL IDRETRY try_again
      Abort "${APP} is still open, so it was not uninstalled. Nothing was changed."
    ${EndIf}
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  DeleteRegKey HKLM "${UNKEY}"
  ; the panel's browser cache. rd does not follow links, and this folder is one any program can write to
  SetShellVarContext current
  nsExec::Exec '"$SYSDIR\cmd.exe" /c rd /s /q "$LOCALAPPDATA\EventHorizon"'
  Pop $0
  SetShellVarContext all
  ; settings, logs and undo journals stay unless asked: the journals are what Undo needs
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Also delete ${APP}'s settings, logs and undo journals?$\n$\nThey are in $APPDATA\EventHorizon. The undo journals are what lets ${APP} put its changes back later, so keep them unless you are done with it for good." /SD IDNO IDNO keep_data
    RMDir /r "$APPDATA\EventHorizon"
  keep_data:
SectionEnd
