; MKS Desktop Ultimate - NSIS Custom Installer Script
; This file is included by the generated NSIS script

; Custom pages
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "WinMessages.nsh"

; Custom variables
Var MKS_INSTALL_PATH
Var MKS_START_MENU
Var MKS_DESKTOP_SHORTCUT
Var MKS_AUTO_START

; Custom page: Additional options
!define MUI_CUSTOMFUNCTION_PRE MKS_CustomOptionsPage

Function MKS_CustomOptionsPage
    !insertmacro MUI_HEADER_TEXT "Opciones adicionales" "Configura opciones de instalación"
    
    ; Create checkboxes
    ${NSD_CreateCheckbox} 0 0 100% 12u "Crear acceso directo en el Escritorio"
    Pop $MKS_DESKTOP_SHORTCUT
    ${NSD_Check} $MKS_DESKTOP_SHORTCUT
    
    ${NSD_CreateCheckbox} 0 18u 100% 12u "Crear acceso en el Menú Inicio"
    Pop $MKS_START_MENU
    ${NSD_Check} $MKS_START_MENU
    
    ${NSD_CreateCheckbox} 0 36u 100% 12u "Iniciar MKS Desktop al iniciar sesión"
    Pop $MKS_AUTO_START
    ${NSD_Check} $MKS_AUTO_START
FunctionEnd

Function MKS_CustomOptionsPageLeave
    ${NSD_GetState} $MKS_DESKTOP_SHORTCUT $0
    StrCmp $0 ${BST_CHECKED} 0 +2
    WriteRegStr HKLM "Software\MKS Desktop" "DesktopShortcut" "1"
    
    ${NSD_GetState} $MKS_START_MENU $0
    StrCmp $0 ${BST_CHECKED} 0 +2
    WriteRegStr HKLM "Software\MKS Desktop" "StartMenuShortcut" "1"
    
    ${NSD_GetState} $MKS_AUTO_START $0
    StrCmp $0 ${BST_CHECKED} 0 +2
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MKS Desktop" '"$INSTDIR\mks-desktop.exe" --minimized'
FunctionEnd

; Add custom page after directory page
!define MUI_PAGE_CUSTOM_PRE MKS_CustomOptionsPage
!define MUI_PAGE_CUSTOM_LEAVE MKS_CustomOptionsPageLeave
!insertmacro MUI_PAGE_CUSTOM

; Post-install actions
Function MKS_PostInstall
    ; Create desktop shortcut if selected
    ReadRegStr $0 HKLM "Software\MKS Desktop" "DesktopShortcut"
    StrCmp $0 "1" 0 +3
    CreateShortCut "$DESKTOP\MKS Desktop Ultimate.lnk" "$INSTDIR\mks-desktop.exe" "" "$INSTDIR\icon.ico"
    
    ; Create start menu shortcut if selected
    ReadRegStr $0 HKLM "Software\MKS Desktop" "StartMenuShortcut"
    StrCmp $0 "1" 0 +3
    CreateDirectory "$SMPROGRAMS\MKS Desktop"
    CreateShortCut "$SMPROGRAMS\MKS Desktop\MKS Desktop Ultimate.lnk" "$INSTDIR\mks-desktop.exe" "" "$INSTDIR\icon.ico"
    CreateShortCut "$SMPROGRAMS\MKS Desktop\Desinstalar.lnk" "$INSTDIR\uninstall.exe" "" "$INSTDIR\icon.ico"
    
    ; Register protocol handlers
    WriteRegStr HKLM "Software\Classes\mks-desktop" "" "URL:MKS Desktop Protocol"
    WriteRegStr HKLM "Software\Classes\mks-desktop" "URL Protocol" ""
    WriteRegStr HKLM "Software\Classes\mks-desktop\DefaultIcon" "" "$INSTDIR\icon.ico"
    WriteRegStr HKLM "Software\Classes\mks-desktop\shell\open\command" "" '"$INSTDIR\mks-desktop.exe" "%1"'
    
    ; Register file associations
    WriteRegStr HKLM "Software\Classes\.mks" "" "MKSDesktopFile"
    WriteRegStr HKLM "Software\Classes\.mks" "Content Type" "application/x-mks-desktop"
    WriteRegStr HKLM "Software\Classes\MKSDesktopFile" "" "Archivo MKS Desktop"
    WriteRegStr HKLM "Software\Classes\MKSDesktopFile\DefaultIcon" "" "$INSTDIR\icon.ico"
    WriteRegStr HKLM "Software\Classes\MKSDesktopFile\shell\open\command" "" '"$INSTDIR\mks-desktop.exe" "%1"'
    
    ; Clean up registry flags
    DeleteRegKey HKLM "Software\MKS Desktop"
FunctionEnd

; Uninstall actions
Function MKS_PreUninstall
    ; Remove desktop shortcut
    Delete "$DESKTOP\MKS Desktop Ultimate.lnk"
    
    ; Remove start menu folder
    RMDir /r "$SMPROGRAMS\MKS Desktop"
    
    ; Remove protocol handlers
    DeleteRegKey HKLM "Software\Classes\mks-desktop"
    
    ; Remove file associations
    DeleteRegKey HKLM "Software\Classes\.mks"
    DeleteRegKey HKLM "Software\Classes\MKSDesktopFile"
    
    ; Remove auto-start
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "MKS Desktop"
FunctionEnd

; Custom welcome page
Function MKS_WelcomeInit
    !insertmacro MUI_HEADER_TEXT "Bienvenido al instalador de MKS Desktop Ultimate" "Este asistente instalará MKS Desktop Ultimate en su computadora.$\n$\nHaga clic en Siguiente para continuar."
FunctionEnd

!define MUI_PAGE_CUSTOM_PRE MKS_WelcomeInit
!insertmacro MUI_PAGE_CUSTOM