#!/bin/bash
# Écrit sur la sortie le script d'installation Linux d'une version : la somme du zip y est en dur.
# Usage : tools/generer_installeur_linux.sh <scriibe-linux-x64.zip> <x.y.z> <propriétaire/dépôt> [adresse du zip, pour les essais]
# Lancé par release-linux.yml, et de nouveau par signer_manifeste.sh pour vérifier que le script du brouillon est bien celui-là.
set -euo pipefail
cd "$(dirname "$0")/.."
zip="$1"; version="$2"; depot="$3"
url="${4:-https://github.com/$depot/releases/download/v$version/scriibe-linux-x64.zip}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Version invalide : $version" >&2; exit 1; }
[[ "$depot" =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$ ]] || { echo "Dépôt invalide : $depot" >&2; exit 1; }
if command -v sha256sum >/dev/null; then somme="$(sha256sum "$zip" | cut -d' ' -f1)"; else somme="$(shasum -a 256 "$zip" | cut -d' ' -f1)"; fi
sed -e "s|@VERSION@|$version|g" -e "s|@URL@|$url|g" -e "s|@SHA256@|$somme|g" packaging/linux/installer-scriibe-linux.sh.in
