; Register a candidate for Open With. Leave each extension's default and
; Explorer's UserChoice alone, including on upgrades and uninstallation.
!macro AudioExtension ACTION EXT
  !if "${ACTION}" == "add"
    WriteRegStr HKCU "Software\Classes\.${EXT}\OpenWithProgids" "${PRODUCTNAME}.Audio" ""
  !else
    DeleteRegValue HKCU "Software\Classes\.${EXT}\OpenWithProgids" "${PRODUCTNAME}.Audio"
    DeleteRegKey /ifempty HKCU "Software\Classes\.${EXT}\OpenWithProgids"
    DeleteRegKey /ifempty HKCU "Software\Classes\.${EXT}"
  !endif
!macroend

!macro AudioExtensions ACTION
  !insertmacro AudioExtension ${ACTION} mp3
  !insertmacro AudioExtension ${ACTION} flac
  !insertmacro AudioExtension ${ACTION} ogg
  !insertmacro AudioExtension ${ACTION} oga
  !insertmacro AudioExtension ${ACTION} wav
  !insertmacro AudioExtension ${ACTION} m4a
  !insertmacro AudioExtension ${ACTION} aac
  !insertmacro AudioExtension ${ACTION} alac
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKCU "Software\Classes\${PRODUCTNAME}.Audio" "" "${PRODUCTNAME} audio"
  WriteRegStr HKCU "Software\Classes\${PRODUCTNAME}.Audio\DefaultIcon" "" '"$INSTDIR\${MAINBINARYNAME}.exe",0'
  WriteRegStr HKCU "Software\Classes\${PRODUCTNAME}.Audio\shell\open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
  !insertmacro AudioExtensions add
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "Software\Classes\${PRODUCTNAME}.Audio"
  !insertmacro AudioExtensions remove
!macroend
