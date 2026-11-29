#!/usr/bin/env bash
# Vérifie qu'un exécutable à publier ne contient ni la clé publique d'essai ni l'adresse du dépôt d'essai (fonctionnalité Cargo
# `depot-essai`, docs/CADRAGE_MISES_A_JOUR.md § 0, R7), et qu'il contient bien la clé courante (preuve que la recherche marche).
# Usage : tools/verifier_sans_essai.sh target/release/scriibe(.exe)
set -euo pipefail
exe="${1:?Usage : tools/verifier_sans_essai.sh <exécutable>}"
racine="$(cd "$(dirname "$0")/.." && pwd)"
valeur() { grep -m1 "$1" | sed 's/.*"\(.*\)".*/\1/'; }
cle_courante="$(valeur '^const KEY_CURRENT' < "$racine/crates/cli/src/web/manifest.rs")"
cle_essai="$(valeur '^const KEY_TEST' < "$racine/crates/cli/src/web/manifest.rs")"
depot_essai="$(grep -A1 '^#\[cfg(feature = "depot-essai")\]' "$racine/crates/cli/src/web/update.rs" | valeur 'pub const REPO')"
[ -n "$cle_courante" ] && [ -n "$cle_essai" ] && [ -n "$depot_essai" ] || { echo "Clés ou dépôt introuvables dans le code source"; exit 1; }
grep -a -F -q "$cle_courante" "$exe" || { echo "ÉCHEC : la clé courante n'est pas dans $exe (recherche inopérante ?)"; exit 1; }
if grep -a -F -q "$cle_essai" "$exe"; then echo "ÉCHEC : $exe contient la clé d'essai (compilé avec depot-essai ?)"; exit 1; fi
if grep -a -F -q "$depot_essai" "$exe"; then echo "ÉCHEC : $exe contient l'adresse du dépôt d'essai ($depot_essai)"; exit 1; fi
echo "OK : $exe ne contient ni la clé ni le dépôt d'essai"
