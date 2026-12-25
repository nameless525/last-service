Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma
!include MUI2.nsh
!include x64.nsh
!include WordFunc.nsh
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\dev.sapphire.lastservice"
!define GAME "$LOCALAPPDATA\Programs\Last Service"
Name "Last Service"
OutFile "${WORK}\Last-Service-Windows-x64.exe"
InstallDir "${GAME}"
BrandingText "Last Service  ${VERSION}   /   Windows x64"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Last Service"
VIAddVersionKey "FileDescription" "Last Service Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Last Service"

!define MUI_ICON "LastService.ico"
!define MUI_UNICON "LastService.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "Wizard.bmp"
!define MUI_WELCOMEPAGE_TITLE "Install Last Service"
!define MUI_WELCOMEPAGE_TEXT "Setup installs Last Service ${VERSION} for your Windows account and adds shortcuts to your desktop and Start menu.$\r$\n$\r$\nClose the game before updating it. Your scores will be kept."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Ready to play"
!define MUI_FINISHPAGE_TEXT "You can start Last Service from your desktop or Start menu."
!define MUI_FINISHPAGE_RUN "$INSTDIR\last-service.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Play Last Service"
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Remove Last Service and its shortcuts from this account? Your saved scores will be kept."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

!macro Fail reason
    MessageBox MB_OK|MB_ICONSTOP "${reason}" /SD IDOK
    SetErrorLevel 2
    Abort
!macroend

!macro Initialize
    SetShellVarContext current
    SetRegView 64
    System::Call 'kernel32::CreateMutexW(p0, i0, w "Local\dev.sapphire.lastservice.setup") p.r0 ?e'
    Pop $1
    ${If} $1 = 183
        !insertmacro Fail "Last Service setup is already running."
    ${EndIf}
!macroend

Function .onInit
    ${IfNot} ${RunningX64}
        !insertmacro Fail "Last Service requires 64-bit Windows."
    ${EndIf}
    !insertmacro Initialize
    StrCpy $INSTDIR "${GAME}"
    ReadRegStr $0 HKCU "${APPKEY}" "DisplayVersion"
    ${If} $0 != ""
        ${VersionCompare} "$0" "${VERSION}" $1
        ${If} $1 = 1
            !insertmacro Fail "A newer version of Last Service is already installed."
        ${EndIf}
    ${EndIf}
FunctionEnd

Function un.onInit
    !insertmacro Initialize
    ReadRegStr $0 HKCU "${APPKEY}" "InstallLocation"
    ${If} $INSTDIR != "${GAME}"
    ${OrIf} $0 != "$INSTDIR"
        !insertmacro Fail "Run the uninstaller from the installed game folder."
    ${EndIf}
FunctionEnd

; A running game's executable cannot be opened for writing. Never terminate it.
!macro CheckClosed
    ${If} ${FileExists} "$INSTDIR\last-service.exe"
        System::Call 'kernel32::CreateFileW(w "$INSTDIR\last-service.exe", i 0x40000000, i 1, p0, i 3, i 0, p0) p.r0'
        ${If} $0 = -1
            !insertmacro Fail "Close Last Service and try again."
        ${EndIf}
        System::Call 'kernel32::CloseHandle(p r0)'
    ${EndIf}
!macroend

; Delete exact filenames only, so user files survive removal.
!macro RemovePayload
    !include "${WORK}\remove.nsh"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR\assets\art"
    RMDir "$INSTDIR\assets\audio"
    RMDir "$INSTDIR\assets\fonts"
    RMDir "$INSTDIR\assets"
    RMDir "$INSTDIR"
!macroend

Section "Last Service"
    !insertmacro CheckClosed
    ReadRegStr $0 HKCU "${APPKEY}" "InstallLocation"
    ${If} ${FileExists} "$INSTDIR\*.*"
    ${AndIf} $0 != "$INSTDIR"
        !insertmacro Fail "The folder $INSTDIR already exists. Move it before installing."
    ${EndIf}
    ${If} ${FileExists} "$INSTDIR.previous\*.*"
    ${OrIf} ${FileExists} "$INSTDIR.installing\*.*"
        !insertmacro Fail "Move the previous or incomplete Last Service installation out of $LOCALAPPDATA\Programs and try again."
    ${EndIf}
    ; Extract first. Both directory renames stay on the same volume.
    ClearErrors
    SetOutPath "$INSTDIR.installing"
    File /r "${WORK}\payload\*.*"
    WriteUninstaller "$INSTDIR.installing\Uninstall.exe"
    SetOutPath "$LOCALAPPDATA\Programs"
    IfErrors failed
    ${If} ${FileExists} "$INSTDIR\*.*"
        Rename "$INSTDIR" "$INSTDIR.previous"
        IfErrors failed
    ${EndIf}
    Rename "$INSTDIR.installing" "$INSTDIR"
    IfErrors 0 switched
    Rename "$INSTDIR.previous" "$INSTDIR"
failed:
    StrCpy $INSTDIR "${GAME}.installing"
    !insertmacro RemovePayload
    !insertmacro Fail "Could not install Last Service. Close the game and check the available disk space."
switched:
    ${If} ${FileExists} "$INSTDIR.previous\*.*"
        StrCpy $INSTDIR "${GAME}.previous"
        !insertmacro RemovePayload
        StrCpy $INSTDIR "${GAME}"
    ${EndIf}
    ClearErrors
    SetOutPath "$INSTDIR"
    WriteRegStr HKCU "${APPKEY}" "DisplayName" "Last Service"
    WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\LastService.ico"
    WriteRegStr HKCU "${APPKEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${APPKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegDWORD HKCU "${APPKEY}" "EstimatedSize" ${SIZE_KB}
    WriteRegDWORD HKCU "${APPKEY}" "NoModify" 1
    WriteRegDWORD HKCU "${APPKEY}" "NoRepair" 1
    CreateShortcut "$SMPROGRAMS\Last Service.lnk" "$INSTDIR\last-service.exe" "" "$INSTDIR\LastService.ico"
    CreateShortcut "$DESKTOP\Last Service.lnk" "$INSTDIR\last-service.exe" "" "$INSTDIR\LastService.ico"
    ${If} ${Errors}
        !insertmacro Fail "The game is installed in $INSTDIR but Windows could not finish creating shortcuts or the uninstall entry."
    ${EndIf}
SectionEnd

Section "Uninstall"
    !insertmacro CheckClosed
    SetOutPath "$TEMP"
    !insertmacro RemovePayload
    ${If} ${FileExists} "$INSTDIR\last-service.exe"
        !insertmacro Fail "Could not remove Last Service. Close the game and try again."
    ${EndIf}
    Delete "$SMPROGRAMS\Last Service.lnk"
    Delete "$DESKTOP\Last Service.lnk"
    DeleteRegKey HKCU "${APPKEY}"
SectionEnd
