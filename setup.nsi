Target amd64-unicode
Unicode true
RequestExecutionLevel user
Name "SenaClips"
OutFile "dist/SenaClips-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\SenaClips"
SetCompressor zlib
Icon "icon.ico"
UninstallIcon "icon.ico"
!include "MUI2.nsh"
!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\SenaClips.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!define REGPATH "Software\Microsoft\Windows\CurrentVersion\Uninstall\SenaClips"
Section
 SetShellVarContext current
 SetOutPath "$INSTDIR"
 File /r "dist\app\*"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortCut "$DESKTOP\SenaClips.lnk" "$INSTDIR\SenaClips.exe"
 CreateShortCut "$SMPROGRAMS\SenaClips.lnk" "$INSTDIR\SenaClips.exe"
 WriteRegStr HKCU "${REGPATH}" "DisplayName" "SenaClips"
 WriteRegStr HKCU "${REGPATH}" "DisplayVersion" "0.1.0"
 WriteRegStr HKCU "${REGPATH}" "DisplayIcon" "$INSTDIR\SenaClips.exe"
 WriteRegStr HKCU "${REGPATH}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
 SetShellVarContext current
 Delete "$DESKTOP\SenaClips.lnk"
 Delete "$SMPROGRAMS\SenaClips.lnk"
 !include "dist\uninstall.nsh"
 RMDir "$INSTDIR\tessdata"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 DeleteRegKey HKCU "${REGPATH}"
SectionEnd
