#!/bin/bash
# Construit l'image disque d'installation du Mac : Scriibe.app, un lien « Applications » et le fond à flèche.
# Scriibe seul : les moteurs et les modèles sont posés par Scriibe au premier lancement.
# Usage : tools/faire_dmg_macos.sh [Scriibe.app] [sortie.dmg]
# Sans argument : assemble l'application depuis target/release/scriibe et écrit target/Scriibe-macos.dmg (essai local).
# L'image n'est pas signée (pas de compte Apple payant) : l'avertissement de macOS est expliqué dans l'Aide et le guide.
# La disposition de la fenêtre est réglée par le Finder (macOS peut demander d'autoriser le Terminal à le piloter) ; si c'est
# refusé, l'image est construite quand même, sans fond ni placement des icônes.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
app="${1:-}"
sortie="${2:-$repo/target/Scriibe-macos.dmg}"

# Hors du dossier Documents : iCloud y remet des attributs Finder que codesign refuse.
tmp="$(mktemp -d)"
volume=""
nettoyer() {
  if [ -n "$volume" ] && [ -d "$volume" ]; then hdiutil detach "$volume" -force -quiet || true; fi
  rm -rf "$tmp"
}
trap nettoyer EXIT

if [ -z "$app" ]; then
  SCRIIBE_APP_SORTIE="$tmp/app" "$repo/tools/faire_app_macos.sh"
  app="$tmp/app/Scriibe.app"
fi
[ -d "$app" ] || { echo "Application introuvable : $app"; exit 1; }

mkdir -p "$tmp/contenu/.background"
ditto "$app" "$tmp/contenu/Scriibe.app"
ln -s /Applications "$tmp/contenu/Applications"
sips -s format png "$repo/packaging/macos/dmg-fond.svg" --out "$tmp/fond.png" >/dev/null
sips -s format png -z 720 1200 "$repo/packaging/macos/dmg-fond.svg" --out "$tmp/fond@2x.png" >/dev/null
tiffutil -cathidpicheck "$tmp/fond.png" "$tmp/fond@2x.png" -out "$tmp/contenu/.background/fond.tiff" >/dev/null 2>&1

hdiutil create -quiet -volname Scriibe -srcfolder "$tmp/contenu" -fs HFS+ -format UDRW "$tmp/brouillon.dmg"
# Le Finder ne voit que les volumes affichables (pas de -nobrowse). Un « Scriibe » déjà monté donne « Scriibe 1 ».
volume="$(hdiutil attach "$tmp/brouillon.dmg" -readwrite -noautoopen -noverify | sed -n 's|.*\(/Volumes/.*\)$|\1|p' | head -1)"
[ -n "$volume" ] || { echo "Montage de l'image impossible."; exit 1; }
if ! osascript - "$(basename "$volume")" >/dev/null <<'APPLESCRIPT'
on run argv
  set nom to item 1 of argv
  with timeout of 60 seconds
    tell application "Finder"
      tell disk nom
        open
        set current view of container window to icon view
        set toolbar visible of container window to false
        set statusbar visible of container window to false
        set the bounds of container window to {200, 120, 800, 508}
        set reglages to the icon view options of container window
        set arrangement of reglages to not arranged
        set icon size of reglages to 96
        set background picture of reglages to file ".background:fond.tiff"
        set position of item "Scriibe.app" of container window to {150, 170}
        set position of item "Applications" of container window to {450, 170}
        update without registering applications
        delay 1
        close
      end tell
    end tell
  end timeout
end run
APPLESCRIPT
then
  echo "Attention : le Finder n'a pas pu être piloté, l'image n'aura ni fond ni icônes placées." >&2
fi
sync
rm -rf "$volume/.fseventsd"
detache=""
for _ in 1 2 3 4 5; do
  if hdiutil detach "$volume" -quiet; then detache=1; break; fi
  sleep 1
done
[ -n "$detache" ] || { echo "Démontage de l'image impossible : $volume"; exit 1; }
volume=""

mkdir -p "$(dirname "$sortie")"
hdiutil convert "$tmp/brouillon.dmg" -quiet -format UDZO -imagekey zlib-level=9 -ov -o "$sortie"
echo "Image disque : $sortie ($(du -h "$sortie" | cut -f1 | tr -d ' '))"
