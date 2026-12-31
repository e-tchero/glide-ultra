; Glide Ultra: glass-only, per-user Windows installer.
Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"

Name "Glide Ultra"
OutFile "..\release\GlideUltra_${VERSION}_setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Glide Ultra"
InstallDirRegKey HKCU "Software\GlideUltra" "Folder"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText "Glide Ultra ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Glide Ultra"
VIAddVersionKey "FileDescription" "Glide Ultra glass cursor"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT licence"

!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\GlideUltra"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"

!define MUI_ICON "..\assets\glide.ico"
!define MUI_UNICON "..\assets\glide.ico"
!define MUI_WELCOMEPAGE_TITLE "Glide Ultra"
!define MUI_WELCOMEPAGE_TEXT "A lightweight animated cursor in liquid glass. It installs for your Windows account and needs no administrator. Your normal cursor is restored when Glide Ultra exits."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Glide Ultra is ready"
!define MUI_FINISHPAGE_TEXT "Press Ctrl+Alt+G to pause or resume. Press Ctrl+Alt+Q to exit."
!define MUI_FINISHPAGE_RUN "$INSTDIR\GlideUltra.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start Glide Ultra now"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function StopGlideUltra
  nsExec::ExecToLog 'taskkill /F /IM GlideUltra.exe'
  Pop $0
  Sleep 700
FunctionEnd

Function un.StopGlideUltra
  nsExec::ExecToLog 'taskkill /F /IM GlideUltra.exe'
  Pop $0
  Sleep 700
FunctionEnd

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Glide Ultra requires 64-bit Windows 10 or 11."
    Abort
  ${EndIf}
FunctionEnd

Section "Glide Ultra" Main
  SectionIn RO
  Call StopGlideUltra
  SetOutPath "$INSTDIR"
  File "..\target\release\GlideUltra.exe"
  File /oname=LICENSE.txt "..\LICENSE"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Glide Ultra.lnk" "$INSTDIR\GlideUltra.exe"
  WriteRegStr HKCU "Software\GlideUltra" "Folder" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Glide Ultra"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\GlideUltra.exe"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "ETCHERO"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

Section /o "Start with Windows" Startup
  WriteRegStr HKCU "${RUN}" "GlideUltra" '"$INSTDIR\GlideUltra.exe"'
SectionEnd

LangString MainText ${LANG_ENGLISH} "The lightweight glass cursor."
LangString StartupText ${LANG_ENGLISH} "Launch Glide Ultra when you sign in."
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${Main} $(MainText)
  !insertmacro MUI_DESCRIPTION_TEXT ${Startup} $(StartupText)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  Call un.StopGlideUltra
  Delete "$INSTDIR\GlideUltra.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Glide Ultra.lnk"
  DeleteRegValue HKCU "${RUN}" "GlideUltra"
  DeleteRegKey HKCU "${UNINSTALL}"
  DeleteRegKey HKCU "Software\GlideUltra"
SectionEnd
