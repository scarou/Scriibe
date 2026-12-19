#!/bin/bash
# Essai du script d'installation Linux dans un dossier personnel factice, avec un faux programme et sans réseau.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/zip" "$tmp/home"
printf '#!/bin/sh\necho "faux scriibe $*"\n' > "$tmp/zip/scriibe"
(cd "$tmp/zip" && zip -q ../scriibe.zip scriibe)
printf '#!/bin/sh\necho x86_64\n' > "$tmp/bin/uname"
printf '#!/bin/sh\necho "libwebkit2gtk-4.1.so.0 libayatana-appindicator3.so.1 libasound.so.2"\n' > "$tmp/bin/ldconfig"
chmod +x "$tmp/bin/"*
tools/generer_installeur_linux.sh "$tmp/scriibe.zip" 9.9.9 scarou/Scriibe "file://$tmp/scriibe.zip" > "$tmp/installer.sh"
lancer() { env -u DISPLAY -u WAYLAND_DISPLAY -u XDG_DATA_HOME -u XDG_CONFIG_HOME HOME="$tmp/home" PATH="$tmp/bin:$PATH" bash "$tmp/installer.sh" "$@"; }
echec() { echo "ÉCHEC : $1"; exit 1; }
programme="$tmp/home/.local/opt/Scriibe/scriibe"
lanceur="$tmp/home/.local/share/applications/fr.scriibe.Scriibe.desktop"

bash -n "$tmp/installer.sh"
[ "$(wc -l < "$tmp/installer.sh")" -lt 150 ] || echec "150 lignes ou plus"
[ "$(grep -v '^ *#' "$tmp/installer.sh" | grep -c sudo)" = 1 ] || echec "sudo ailleurs que dans la ligne affichée"
grep -v '^ *#' "$tmp/installer.sh" | grep sudo | grep -q 'echo ' || echec "sudo exécuté"

echo n | lancer >/dev/null; [ ! -e "$programme" ] || echec "installé sans accord"
echo o | lancer >/dev/null; [ -x "$programme" ] && grep -q "Exec=\"$programme\" lancer" "$lanceur" || echec "installation"

sed 's/^SHA256=.*/SHA256="0000000000000000000000000000000000000000000000000000000000000000"/' "$tmp/installer.sh" > "$tmp/faux.sh"
mv "$programme" "$tmp/garde"
if echo o | HOME="$tmp/home" PATH="$tmp/bin:$PATH" bash "$tmp/faux.sh" >/dev/null 2>&1; then echec "somme fausse acceptée"; fi
[ ! -e "$programme" ] || echec "écrit malgré une somme fausse"
mv "$tmp/garde" "$programme"

printf 'n\no\n' | lancer --desinstaller >/dev/null
[ ! -e "$programme" ] && [ ! -e "$lanceur" ] || echec "désinstallation"
echo "Installateur Linux : essais réussis."
