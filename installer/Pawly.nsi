Unicode true
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma
!include MUI2.nsh
!include x64.nsh
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pawly"
!define ICON "..\rust\desktop\assets\pawly.ico"
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"

Name "Pawly"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Pawly"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Pawly"
VIAddVersionKey "FileDescription" "Pawly Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Pawly contributors"
BrandingText "Pawly ${VERSION}"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Pawly.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"

LangString DesktopLink ${LANG_SIMPCHINESE} "创建桌面快捷方式"
LangString DesktopLink ${LANG_ENGLISH} "Create a desktop shortcut"
LangString CloseApp ${LANG_SIMPCHINESE} "请先从系统托盘退出 Pawly，然后重试。"
LangString CloseApp ${LANG_ENGLISH} "Quit Pawly from the system tray and try again."
LangString WrongArch ${LANG_SIMPCHINESE} "请使用 64 位 Windows。"
LangString WrongArch ${LANG_ENGLISH} "Pawly requires 64-bit Windows."

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP|MB_OK "$(WrongArch)" /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
FunctionEnd

Section "Pawly" Core
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  retry:
  ClearErrors
  SetOverwrite try
  File /oname=Pawly.exe "${APP}"
  IfErrors 0 installed
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseApp)" /SD IDCANCEL IDRETRY retry
  Abort
  installed:
  SetOverwrite on
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Pawly.lnk" "$INSTDIR\Pawly.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Pawly"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "Publisher" "AnnCube"
  WriteRegStr HKCU "${KEY}" "URLInfoAbout" "https://github.com/AnnCube/Pawly-Desktop"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Pawly.exe"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0
SectionEnd

Section /o "$(DesktopLink)" Shortcut
  CreateShortcut "$DESKTOP\Pawly.lnk" "$INSTDIR\Pawly.exe"
  WriteRegDWORD HKCU "${KEY}" "DesktopShortcut" 1
SectionEnd

Section "Uninstall"
  SetRegView 64
  SetShellVarContext current
  retry:
  ClearErrors
  Delete "$INSTDIR\Pawly.exe"
  IfErrors 0 removed
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseApp)" /SD IDCANCEL IDRETRY retry
  Abort
  removed:
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Pawly"
  ${If} $0 == '"$INSTDIR\Pawly.exe" --background'
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Pawly"
  ${EndIf}
  ReadRegDWORD $0 HKCU "${KEY}" "DesktopShortcut"
  ${If} $0 == 1
    Delete "$DESKTOP\Pawly.lnk"
  ${EndIf}
  Delete "$SMPROGRAMS\Pawly.lnk"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
