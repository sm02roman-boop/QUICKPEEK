; Removes the "Start with Windows" entry when QuickPeek is uninstalled. During
; an update the old copy is removed first, and the choice must survive that.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "QuickPeek"
  ${EndIf}
!macroend
