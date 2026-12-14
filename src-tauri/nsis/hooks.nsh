!macro NSIS_HOOK_POSTINSTALL
  ; Le dictionnaire personnel repart toujours vierge à l'installation
  ${If} $UpdateMode <> 1
    Delete "$APPDATA\KaneDys\dictionnaire.txt"
    Delete "$APPDATA\KaneDys\dictionnaire.txt.tmp"
    Delete "$APPDATA\KaneDys\dictionnaire.avant-1.0.10.txt"
  ${EndIf}
!macroend
