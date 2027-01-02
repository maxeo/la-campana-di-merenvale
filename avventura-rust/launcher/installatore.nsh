; Ciò che l'installatore di Tauri non sa del launcher: la 0.1 teneva qui la pagina del gioco, e il gioco adesso sta fra i dati.
!macro NSIS_HOOK_POSTINSTALL
  RMDir /r "$INSTDIR\avventura"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; col gioco aperto si toglierebbe a metà: si chiede di chiuderlo, e il launcher resta
  ${If} $UpdateMode <> 1
    !insertmacro CheckIfAppIsRunning "Merenvale.exe" "${PRODUCTNAME}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; il programma del gioco se ne va col launcher; partite, immagini, suoni e voci solo se lo si chiede
  ${If} $UpdateMode <> 1
    SetShellVarContext current
    RMDir /r "$LOCALAPPDATA\${BUNDLEID}\gioco"
    RMDir /r "$LOCALAPPDATA\${BUNDLEID}\launcher"
    RMDir "$LOCALAPPDATA\${BUNDLEID}"
    RMDir "$APPDATA\${BUNDLEID}.launcher"
  ${EndIf}
!macroend
