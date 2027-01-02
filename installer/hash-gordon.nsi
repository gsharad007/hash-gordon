; WHY: built by scripts/build-installer.sh, which defines OUT, BIN, VERSION and maybe XPI
Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

Name "Hash Gordon"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Hash Gordon"
RequestExecutionLevel user

!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\HashGordon"

; WHY: a program that is running cannot be replaced or removed
!macro STOP_RUNNING
    nsExec::Exec 'taskkill /f /im hash-gordon-tray.exe'
    nsExec::Exec 'taskkill /f /im hash-gordon-watch.exe'
    nsExec::Exec 'taskkill /f /im hash-gordon-host.exe'
!macroend

!define MUI_ICON "..\assets\hash-gordon.ico"
!define MUI_UNICON "..\assets\hash-gordon.ico"

!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Hash Gordon" SEC_APP
    SectionIn RO
    !insertmacro STOP_RUNNING
    SetOutPath "$INSTDIR"
    File "${BIN}\hash-gordon.exe"
    File "${BIN}\hash-gordon-host.exe"
    File "${BIN}\hash-gordon-watch.exe"
    File "${BIN}\hash-gordon-tray.exe"
    File "..\assets\hash-gordon.ico"
    File "..\LICENSE"
    File "..\README.md"
    ExecWait '"$INSTDIR\hash-gordon.exe" browser install' $0
    ${If} $0 <> 0
        MessageBox MB_OK "The browser was not told of the app. Run: hash-gordon browser install" /SD IDOK
        SetErrorLevel 2
    ${EndIf}
    ExecWait '"$INSTDIR\hash-gordon.exe" menu install' $0
    ${If} $0 <> 0
        MessageBox MB_OK "The right-click menu was not added. Run: hash-gordon menu install" /SD IDOK
        SetErrorLevel 2
    ${EndIf}
    WriteUninstaller "$INSTDIR\uninstall.exe"
    CreateShortcut "$SMPROGRAMS\Hash Gordon.lnk" "$INSTDIR\hash-gordon-tray.exe" "" "$INSTDIR\hash-gordon.ico"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Hash Gordon"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\hash-gordon.ico"
    WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
SectionEnd

Section "Start with Windows, in the taskbar" SEC_START
    WriteRegStr HKCU "${RUN}" "hash-gordon" '"$INSTDIR\hash-gordon-tray.exe"'
SectionEnd

!ifdef XPI
; WHY: a browser does not let an installer add an extension by itself, so it asks once
Section "Browser extension for LibreWolf or Firefox" SEC_EXT
    File /oname=hash-gordon.xpi "${XPI}"
    ReadRegStr $0 HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\librewolf.exe" ""
    ${IfNot} ${FileExists} "$0"
        StrCpy $0 "$PROGRAMFILES64\LibreWolf\librewolf.exe"
    ${EndIf}
    ${IfNot} ${FileExists} "$0"
        ReadRegStr $0 HKLM "Software\Microsoft\Windows\CurrentVersion\App Paths\firefox.exe" ""
    ${EndIf}
    ${If} ${Silent}
        DetailPrint "Add the extension yourself: $INSTDIR\hash-gordon.xpi"
    ${ElseIf} ${FileExists} "$0"
        Exec '"$0" "$INSTDIR\hash-gordon.xpi"'
    ${Else}
        MessageBox MB_OK "No LibreWolf or Firefox was found. Open this file in it later: $INSTDIR\hash-gordon.xpi"
    ${EndIf}
SectionEnd
!endif

; WHY: /NOSTART and /NOEXT leave a part out of a silent install
Function .onInit
    ${GetParameters} $0
    ClearErrors
    ${GetOptions} $0 "/NOSTART" $1
    ${IfNot} ${Errors}
        SectionSetFlags ${SEC_START} 0
    ${EndIf}
!ifdef XPI
    ClearErrors
    ${GetOptions} $0 "/NOEXT" $1
    ${IfNot} ${Errors}
        SectionSetFlags ${SEC_EXT} 0
    ${EndIf}
!endif
FunctionEnd

; WHY: a run at sign in is the next one, so what was asked to start is started now as well
Function .onInstSuccess
    ${If} ${SectionIsSelected} ${SEC_START}
        Exec '"$INSTDIR\hash-gordon-tray.exe"'
    ${EndIf}
FunctionEnd

Section "Uninstall"
    !insertmacro STOP_RUNNING
    ExecWait '"$INSTDIR\hash-gordon.exe" browser remove'
    ExecWait '"$INSTDIR\hash-gordon.exe" icons remove'
    ExecWait '"$INSTDIR\hash-gordon.exe" menu remove'
    DeleteRegValue HKCU "${RUN}" "hash-gordon"
    DeleteRegKey HKCU "${UNINSTALL}"
    Delete "$SMPROGRAMS\Hash Gordon.lnk"
    Delete "$INSTDIR\hash-gordon.exe"
    Delete "$INSTDIR\hash-gordon-host.exe"
    Delete "$INSTDIR\hash-gordon-watch.exe"
    Delete "$INSTDIR\hash-gordon-tray.exe"
    Delete "$INSTDIR\hash-gordon.xpi"
    Delete "$INSTDIR\hash-gordon.ico"
    Delete "$INSTDIR\LICENSE"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
SectionEnd
