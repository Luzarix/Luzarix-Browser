; Luzarix Browser: what its installer does beyond Tauri's template (docs/development/installer.md).

; Tauri's default folder, %LOCALAPPDATA%\Luzarix Browser, is where the service keeps the profiles: the program goes to
; the folder Windows has for the programs of one user.
!macro LuzarixProgramFolder
  ${If} $INSTDIR == "$LOCALAPPDATA\Luzarix Browser"
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Luzarix Browser"
  ${EndIf}
!macroend

!define MUI_CUSTOMFUNCTION_GUIINIT LuzarixShowFolder
Function LuzarixShowFolder
  !insertmacro LuzarixProgramFolder
FunctionEnd

; Windows replaces no program that runs, but renames one: the old one goes aside and is deleted by a later update.
!macro LuzarixMakeWay PROGRAM
  ${If} ${FileExists} "$INSTDIR\${PROGRAM}"
    ClearErrors
    Delete "$INSTDIR\${PROGRAM}"
    ${If} ${Errors}
      StrCpy $R0 0
      ${DoWhile} ${FileExists} "$INSTDIR\${PROGRAM}.$R0.old"
        IntOp $R0 $R0 + 1
      ${Loop}
      Rename "$INSTDIR\${PROGRAM}" "$INSTDIR\${PROGRAM}.$R0.old"
    ${EndIf}
    ClearErrors
  ${EndIf}
!macroend

!macro LuzarixMakeWayForAll
  Delete "$INSTDIR\*.old"
  ClearErrors
  !insertmacro LuzarixMakeWay "lbd.exe"
  !insertmacro LuzarixMakeWay "lbctl.exe"
  !insertmacro LuzarixMakeWay "lb-mcp.exe"
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro LuzarixProgramFolder
  SetOutPath $INSTDIR
  !insertmacro LuzarixMakeWayForAll
!macroend

; The profiles are closed cleanly and stay in the data folder.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} ${FileExists} "$INSTDIR\lbctl.exe"
    nsExec::Exec '"$INSTDIR\lbctl.exe" --no-start service shutdown --stop-profiles'
    Pop $R0
    ; The service ends within moments of its answer.
    Sleep 1500
  ${EndIf}
  !insertmacro LuzarixMakeWayForAll
!macroend
