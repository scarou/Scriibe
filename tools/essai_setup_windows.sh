#!/bin/bash
# Essai de l'installateur Windows sur une machine jetable (CI) : il installe et désinstalle pour le compte courant.
set -euo pipefail
[ "${GITHUB_ACTIONS:-}" = "true" ] || { echo "Réservé à la CI : il toucherait à la Scriibe de ce compte."; exit 1; }
dossier="$(cygpath -u "$LOCALAPPDATA")/Programs/Scriibe"
raccourci="$(cygpath -u "$APPDATA")/Microsoft/Windows/Start Menu/Programs/Scriibe.lnk"
cle='HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Scriibe'
export MSYS2_ARG_CONV_EXCL='*'
"$(realpath "$1")" /S
for f in "$dossier/scriibe.exe" "$dossier/uninstall.exe" "$raccourci"; do [ -f "$f" ] || { echo "Absent après installation : $f"; exit 1; }; done
reg query "$cle" /v DisplayVersion
# « _?= » : le désinstalleur ne se recopie pas ailleurs, on attend donc sa fin (il laisse alors uninstall.exe).
"$dossier/uninstall.exe" /S "_?=$(cygpath -w "$dossier")"
for f in "$dossier/scriibe.exe" "$raccourci"; do [ ! -e "$f" ] || { echo "Resté après désinstallation : $f"; exit 1; }; done
if reg query "$cle" >/dev/null 2>&1; then echo "Clé de désinstallation restée."; exit 1; fi
echo "Installateur Windows : essai réussi."
