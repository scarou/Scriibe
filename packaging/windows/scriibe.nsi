; Installateur Windows de Scriibe : installation pour le seul compte courant, sans droit d'administrateur.
; makensis /INPUTCHARSET UTF8 /DVERSION=x.y.z /DEXE=chemin\scriibe.exe /DSORTIE=chemin\Scriibe-windows-setup.exe scriibe.nsi
; Les moteurs et les modèles ne sont pas dedans : Scriibe les propose à son premier lancement.
Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"

!define CLE "Software\Microsoft\Windows\CurrentVersion\Uninstall\Scriibe"
Name "Scriibe"
OutFile "${SORTIE}"
InstallDir "$LOCALAPPDATA\Programs\Scriibe"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Scriibe"
VIAddVersionKey "FileDescription" "Installateur de Scriibe"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT"
!define MUI_ICON "..\..\crates\cli\icons\icon.ico"
!define MUI_UNICON "..\..\crates\cli\icons\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\scriibe.exe"
!define MUI_FINISHPAGE_RUN_PARAMETERS "lancer --sans-console"

!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"

LangString Deja ${LANG_FRENCH} "Scriibe est déjà installé dans C:\scriibe. Mets-le à jour depuis Scriibe (Données et système)."
LangString Deja ${LANG_ENGLISH} "Scriibe is already installed in C:\scriibe. Update it from Scriibe (Data and system)."
LangString Deja ${LANG_SPANISH} "Scriibe ya está instalado en C:\scriibe. Actualízalo desde Scriibe (Datos y sistema)."
LangString Ouverte ${LANG_FRENCH} "Scriibe est ouvert. Quitte-le (icône près de l'horloge, puis Quitter) et recommence."
LangString Ouverte ${LANG_ENGLISH} "Scriibe is running. Quit it (icon near the clock, then Quit) and try again."
LangString Ouverte ${LANG_SPANISH} "Scriibe está abierto. Ciérralo (icono junto al reloj, luego Salir) y vuelve a intentarlo."
LangString Donnees ${LANG_FRENCH} "Supprimer aussi réglages, historique, modèles et moteurs ?"
LangString Donnees ${LANG_ENGLISH} "Also delete settings, history, models and engines?"
LangString Donnees ${LANG_SPANISH} "¿Borrar también ajustes, historial, modelos y motores?"

; Un programme en cours d'exécution ne s'ouvre pas en écriture.
!macro FermeeObligatoire
  IfFileExists "$INSTDIR\scriibe.exe" 0 +8
  ClearErrors
  FileOpen $0 "$INSTDIR\scriibe.exe" a
  IfErrors 0 +4
  MessageBox MB_OK|MB_ICONEXCLAMATION "$(Ouverte)" /SD IDOK
  SetErrorLevel 2
  Abort
  FileClose $0
!macroend

Function .onInit
  IfFileExists "C:\scriibe\scriibe.exe" 0 +4
  MessageBox MB_OK|MB_ICONINFORMATION "$(Deja)" /SD IDOK
  SetErrorLevel 2
  Abort
FunctionEnd

Section
  !insertmacro FermeeObligatoire
  SetOutPath "$INSTDIR"
  File "/oname=scriibe.exe" "${EXE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Scriibe.lnk" "$INSTDIR\scriibe.exe" "lancer --sans-console"
  WriteRegStr HKCU "${CLE}" "DisplayName" "Scriibe"
  WriteRegStr HKCU "${CLE}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${CLE}" "DisplayIcon" "$INSTDIR\scriibe.exe"
  WriteRegStr HKCU "${CLE}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CLE}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${CLE}" "NoModify" 1
  WriteRegDWORD HKCU "${CLE}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  !insertmacro FermeeObligatoire
  ; « Non » par défaut. « Oui » : Scriibe montre la liste, demande « oui » et met tout à la Corbeille, programme et raccourci compris.
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(Donnees)" /SD IDNO IDNO programme
  ExecWait '"$INSTDIR\scriibe.exe" desinstaller' $0
  StrCmp $0 "0" fin
  Abort
programme:
  Delete "$INSTDIR\scriibe.exe"
  Delete "$INSTDIR\scriibe.exe.old"
  Delete "$INSTDIR\scriibe.exe.new"
  Delete "$SMPROGRAMS\Scriibe.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Scriibe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${CLE}"
fin:
SectionEnd
