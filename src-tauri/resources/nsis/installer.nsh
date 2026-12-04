; MKS Ultimate WebOS — hooks del instalador NSIS generado por Tauri
;
; Tauri define estos puntos de extensión:
;   NSIS_HOOK_PREINSTALL     — antes de copiar archivos
;   NSIS_HOOK_POSTINSTALL    — después de copiar archivos
;   NSIS_HOOK_PREUNINSTALL   — antes de borrar archivos
;   NSIS_HOOK_POSTUNINSTALL  — después de borrar archivos

!macro NSIS_HOOK_POSTINSTALL
  ; Protocolo personalizado mks-webos://
  WriteRegStr HKLM "Software\Classes\mks-webos" "" "URL:MKS Ultimate WebOS Protocol"
  WriteRegStr HKLM "Software\Classes\mks-webos" "URL Protocol" ""
  WriteRegStr HKLM "Software\Classes\mks-webos\DefaultIcon" "" "$INSTDIR\icon.ico"
  WriteRegStr HKLM "Software\Classes\mks-webos\shell\open\command" "" '"$INSTDIR\mks-ultimate-webos.exe" "%1"'

  ; Asociación de archivos .mks
  WriteRegStr HKLM "Software\Classes\.mks" "" "MKSUltimateWebOSFile"
  WriteRegStr HKLM "Software\Classes\.mks" "Content Type" "application/x-mks-webos"
  WriteRegStr HKLM "Software\Classes\MKSUltimateWebOSFile" "" "Archivo MKS Ultimate WebOS"
  WriteRegStr HKLM "Software\Classes\MKSUltimateWebOSFile\DefaultIcon" "" "$INSTDIR\icon.ico"
  WriteRegStr HKLM "Software\Classes\MKSUltimateWebOSFile\shell\open\command" "" '"$INSTDIR\mks-ultimate-webos.exe" "%1"'

  ; Actualizar base de datos de aplicaciones (si está disponible)
  ${If} ${FileExists} "$INSTDIR\mks-ultimate-webos.exe"
    DetailPrint "MKS Ultimate WebOS instalado correctamente."
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Eliminar protocolo personalizado
  DeleteRegKey HKLM "Software\Classes\mks-webos"

  ; Eliminar asociación de archivos
  DeleteRegKey HKLM "Software\Classes\.mks"
  DeleteRegKey HKLM "Software\Classes\MKSUltimateWebOSFile"

  DetailPrint "Limpieza completada."
!macroend
