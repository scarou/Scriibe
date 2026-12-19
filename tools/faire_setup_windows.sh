#!/bin/bash
# Construit l'installateur Windows (NSIS, présent sur les machines windows-2022 de GitHub, pas sur les plus récentes).
# Usage (Git Bash) : tools/faire_setup_windows.sh <scriibe.exe> <sortie.exe>
set -euo pipefail
cd "$(dirname "$0")/.."
version="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')"
nsis="$(command -v makensis || echo "/c/Program Files (x86)/NSIS/makensis.exe")"
[ -x "$nsis" ] || { echo "makensis introuvable (NSIS)."; exit 1; }
# Git Bash réécrirait les options « /X » en chemins : désactivé, les chemins sont convertis à la main.
exe="$(cygpath -w "$(realpath "$1")")"; sortie="$(cygpath -w "$(realpath -m "$2")")"
MSYS2_ARG_CONV_EXCL='*' "$nsis" /V2 /INPUTCHARSET UTF8 "/DVERSION=$version" "/DEXE=$exe" "/DSORTIE=$sortie" packaging/windows/scriibe.nsi
