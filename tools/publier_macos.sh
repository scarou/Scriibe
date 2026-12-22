#!/bin/bash
# Prépare une version de Scriibe : Scriibe.app signée (« Scribe Dev »), zippée et mise en image disque (Scriibe-macos.dmg), dans une Release GitHub **en brouillon** (invisible des
# Scriibe installés), puis pousse l'étiquette : les workflows Windows et Linux y déposent leurs fichiers attestés. Ensuite
# `tools/signer_manifeste.sh x.y.z` vérifie, signe le manifeste et propose de publier le brouillon.
# Usage : après `cd ui && npm ci && npm run build` et `cargo build --release`, `tools/publier_macos.sh 0.14.0`.
# Dépôt d'essai : `SCRIIBE_DEPOT=scarou/scriibe-essai`, compilation `cargo build --release --features depot-essai`, remote git `essai`.
# Notes de version : le français entier dans un bloc à déplier, puis l'anglais visible (même structure : installation par système,
# mise à jour, nouveautés, détails techniques avec commit, manifeste et essais de tools/essais_systemes.txt). Les nouveautés sont
# obligatoires dans les deux langues : SCRIIBE_NOTES_FR=nouveautes.md SCRIIBE_NOTES_EN=news.md (sans titre « # » ni « ## ») ;
# `tools/publier_macos.sh x.y.z --notes-seules` les affiche à blanc, sans rien vérifier ni publier.
# Montre l'aperçu (version, commit, taille, signature) et ne crée le brouillon qu'après un « oui ».
set -euo pipefail
cd "$(dirname "$0")/.."
version="${1:-}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Usage : tools/publier_macos.sh x.y.z [--notes-seules] (par exemple 0.14.0)"; exit 1; }

# Statut d'essai de chaque système, lu dans tools/essais_systemes.txt (une ligne : système, date ou « - », version facultative).
# $1 : langue de la phrase (fr ou en).
statut_essais() {
  local langue="${1:-fr}" fichier=tools/essais_systemes.txt nom date ver ligne parties=()
  [ -f "$fichier" ] || { echo "Absent : $fichier" >&2; return 1; }
  for systeme in macos:Mac windows:Windows linux:Linux; do
    nom="${systeme#*:}"
    ligne="$(grep -E "^${systeme%%:*}[[:space:]]" "$fichier" || true)"
    [ -n "$ligne" ] || { echo "Ligne « ${systeme%%:*} » absente de $fichier" >&2; return 1; }
    read -r _ date ver <<<"$ligne"
    if [ "$date" = "-" ]; then
      if [ "$langue" = en ]; then parties+=("$nom: not tested"); else parties+=("$nom : non essayé"); fi
    elif [[ "$date" =~ ^([0-9]{4})-([0-9]{2})-([0-9]{2})$ ]]; then
      if [ "$langue" = en ]; then
        parties+=("$nom: tested on $date${ver:+ (version $ver)}")
      else
        parties+=("$nom : essayé le ${BASH_REMATCH[3]}/${BASH_REMATCH[2]}/${BASH_REMATCH[1]}${ver:+ (version $ver)}")
      fi
    else
      echo "Date illisible pour ${systeme%%:*} dans $fichier : $date (attendu AAAA-MM-JJ ou -)" >&2; return 1
    fi
  done
  local texte="" p separateur=" ; "
  [ "$langue" = en ] && separateur="; "
  for p in "${parties[@]}"; do texte+="${texte:+$separateur}$p"; done
  if [ "$langue" = en ]; then echo "Tested by hand: $texte."; else echo "Essais à la main : $texte."; fi
}

# Les nouveautés d'une version, dans les deux langues : sans l'une des deux, rien n'est publié.
verifier_nouveautes() {
  local variable manque=0
  for variable in SCRIIBE_NOTES_FR SCRIIBE_NOTES_EN; do
    if [ -z "${!variable:-}" ]; then
      echo "Nouveautés manquantes : $variable n'est pas donné (un fichier par langue)." >&2; manque=1
    elif [ ! -s "${!variable}" ]; then
      echo "Nouveautés manquantes : le fichier de $variable est absent ou vide (${!variable})." >&2; manque=1
    fi
  done
  return $manque
}

# Texte de la Release, lu par qui vient installer Scriibe sans connaître GitHub : installation d'abord, détails techniques à la fin.
# Étapes et libellés repris de docs/INSTALLATION_*.md (et .en.md) : les changer ici quand un guide change.
notes_version() {
  local commit="$1" essais essais_en fichiers guides
  essais="$(statut_essais fr)" || return 1
  essais_en="$(statut_essais en)" || return 1
  verifier_nouveautes || return 1
  fichiers="https://github.com/$depot/releases/download/v$version"
  guides="https://github.com/scarou/Scriibe/blob/main/docs"
  cat <<NOTES
<details>
<summary>🇫🇷 Lire en français</summary>

## Installer Scriibe

Télécharge **le seul fichier de ton ordinateur**, avec le lien ci-dessous. Les autres fichiers de la liste « Assets », en bas, servent à Scriibe : ne les télécharge pas.

### 🍎 Mac (puce Apple M1 ou plus récente, macOS 14 ou plus récent)

**[⬇️ Scriibe-macos.dmg]($fichiers/Scriibe-macos.dmg)**

1. Ouvre le fichier, puis glisse **Scriibe** sur **Applications**.
2. Dans **Applications**, ouvre Scriibe. macOS le bloque la première fois, c'est normal : clique sur **Terminé**.
3. **Réglages Système → Confidentialité et sécurité**, rubrique **Sécurité** : **Ouvrir quand même**, puis **Ouvrir**.
4. Dans Scriibe, clique sur **Tout installer**, puis donne les trois autorisations demandées.

📖 [Guide complet pas à pas pour Mac]($guides/INSTALLATION_MACOS.md)

### 🪟 Windows (10 ou 11, 64 bits)

**[⬇️ Scriibe-windows-setup.exe]($fichiers/Scriibe-windows-setup.exe)**

1. Double-clique sur le fichier.
2. Si une fenêtre bleue **« Windows a protégé votre ordinateur »** apparaît, c'est normal : **Informations complémentaires**, puis **Exécuter quand même**.
3. Clique sur **Suivant** quand l'installateur le propose, laisse cochée **Lancer Scriibe**, puis **Terminer**.
4. Dans Scriibe, clique sur **Tout installer**.

📖 [Guide complet pas à pas pour Windows]($guides/INSTALLATION_WINDOWS.md)

### 🐧 Linux (PC 64 bits, Ubuntu 25.04 ou plus récent avec GNOME ; expérimental)

**[⬇️ installer-scriibe-linux.sh]($fichiers/installer-scriibe-linux.sh)**

1. Ouvre un terminal (**Ctrl+Alt+T**).
2. Copie cette commande, colle-la avec **Ctrl+Maj+V**, puis Entrée (dossier \`Downloads\` au lieu de \`Téléchargements\` sur certains PC) :
   \`\`\`bash
   bash ~/Téléchargements/installer-scriibe-linux.sh
   \`\`\`
3. Réponds **o** (oui). S'il affiche une commande \`sudo apt install …\`, lance-la, puis relance celle de l'étape 2.
4. Dans Scriibe, clique sur **Tout installer**.

📖 [Guide complet pas à pas pour Linux]($guides/INSTALLATION_LINUX.md) · autre bureau ou session X11 : [guide pour connaisseurs]($guides/INSTALLATION_LINUX_EXPERT.md)

## Déjà installé ?

Dans Scriibe : **Données et système → Version de Scriibe** → **Chercher une nouvelle version** → **Installer et redémarrer**. Réglages, historique et dictionnaire sont conservés.
NOTES
  printf '\n## Nouveautés\n\n'; cat "$SCRIIBE_NOTES_FR" || return 1
  cat <<NOTES

## Détails techniques

Scriibe $version (commit $commit). Chaque fichier d'une mise à jour est vérifié par le manifeste signé \`scriibe-manifest.json\`.

$essais

</details>

## Install Scriibe

Download **only the file for your computer**, with the link below. The other files in the “Assets” list, at the bottom, are used by Scriibe itself: do not download them.

### 🍎 Mac (Apple chip M1 or later, macOS 14 or later)

**[⬇️ Scriibe-macos.dmg]($fichiers/Scriibe-macos.dmg)**

1. Open the file, then drag **Scriibe** onto **Applications**.
2. In **Applications**, open Scriibe. macOS blocks it the first time, which is normal: click **Done**.
3. **System Settings → Privacy & Security**, **Security** section: **Open Anyway**, then **Open**.
4. In Scriibe, click **Install everything**, then grant the three permissions.

📖 [Full step-by-step guide for Mac]($guides/INSTALLATION_MACOS.en.md)

### 🪟 Windows (10 or 11, 64-bit)

**[⬇️ Scriibe-windows-setup.exe]($fichiers/Scriibe-windows-setup.exe)**

1. Double-click the file.
2. If a blue **“Windows protected your PC”** window appears, this is normal: **More info**, then **Run anyway**.
3. Click **Next** when the installer offers it, leave **Run Scriibe** checked, then **Finish**.
4. In Scriibe, click **Install everything**.

📖 [Full step-by-step guide for Windows]($guides/INSTALLATION_WINDOWS.en.md)

### 🐧 Linux (64-bit PC, Ubuntu 25.04 or later with GNOME; experimental)

**[⬇️ installer-scriibe-linux.sh]($fichiers/installer-scriibe-linux.sh)**

1. Open a terminal (**Ctrl+Alt+T**).
2. Copy this command, paste it with **Ctrl+Shift+V**, then Enter (folder \`Téléchargements\` instead of \`Downloads\` on some PCs):
   \`\`\`bash
   bash ~/Downloads/installer-scriibe-linux.sh
   \`\`\`
3. Answer **o** (yes, in French). If it shows a \`sudo apt install …\` command, run it, then run the one in step 2 again.
4. In Scriibe, click **Install everything**.

📖 [Full step-by-step guide for Linux]($guides/INSTALLATION_LINUX.en.md) · other desktop or X11 session: [guide for experienced users]($guides/INSTALLATION_LINUX_EXPERT.en.md)

## Already installed?

In Scriibe: **Data and system → Scriibe version** → **Check for a new version** → **Install and restart**. Settings, history and dictionary are kept.

## What's new

NOTES
  cat "$SCRIIBE_NOTES_EN" || return 1
  cat <<NOTES

## Technical details

Scriibe $version (commit $commit). Every file of an update is verified against the signed manifest \`scriibe-manifest.json\`.

$essais_en
NOTES
}

depot="${SCRIIBE_DEPOT:-scarou/Scriibe}"

# À blanc : affiche les notes que le brouillon recevrait, sans rien vérifier, compiler ni publier.
if [ "${2:-}" = "--notes-seules" ]; then
  notes_version "$(git rev-parse --short=7 HEAD)"
  exit $?
fi
# Avant toute compilation : essais lisibles et nouveautés dans les deux langues.
statut_essais >/dev/null || exit 1
verifier_nouveautes || exit 1
case "$depot" in
  scarou/Scriibe) remote=origin ;;
  scarou/scriibe-essai) remote=essai ;;
  *) echo "Dépôt inconnu : $depot (scarou/Scriibe ou scarou/scriibe-essai)"; exit 1 ;;
esac
[ -f target/release/scriibe ] || { echo "Compile d'abord : cd ui && npm run build, puis cargo build --release"; exit 1; }
[ -z "$(git status --porcelain --untracked-files=no)" ] || { echo "Des changements ne sont pas commités : commite et pousse d'abord."; exit 1; }
git fetch -q "$remote" main
[ "$(git rev-parse HEAD)" = "$(git rev-parse "$remote/main")" ] || { echo "Le commit courant n'est pas celui de $remote/main : pousse (ou tire) d'abord."; exit 1; }
if [ "$(stat -f %m target/release/scriibe)" -lt "$(git log -1 --format=%ct)" ]; then
  echo "Le programme compilé est plus ancien que le dernier commit : relance cargo build --release."; exit 1
fi
if [ "$remote" = origin ]; then
  tools/verifier_sans_essai.sh target/release/scriibe
else
  cle_essai="$(grep -m1 '^const KEY_TEST' crates/cli/src/web/manifest.rs | sed 's/.*"\(.*\)".*/\1/')"
  grep -a -F -q "$cle_essai" target/release/scriibe || { echo "Dépôt d'essai : compile avec cargo build --release --features depot-essai."; exit 1; }
fi
cargo_version="$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')"
[ "$cargo_version" = "$version" ] || { echo "La version de Cargo.toml ($cargo_version) n'est pas $version : change-la, recompile, commite et pousse d'abord (sinon Scriibe se croirait en retard sur sa propre version)."; exit 1; }
tag="v$version"
# Toute livraison a un nouveau numéro : ni Release, ni brouillon, ni étiquette de ce nom.
gh release view "$tag" --repo "$depot" >/dev/null 2>&1 && { echo "La version $tag existe déjà sur $depot (publiée ou en brouillon)."; exit 1; }
[ -z "$(git ls-remote --tags "$remote" "refs/tags/$tag")" ] || { echo "L'étiquette $tag existe déjà sur $depot."; exit 1; }
git rev-parse -q --verify "refs/tags/$tag" >/dev/null && { echo "L'étiquette $tag existe déjà ici : supprime-la (git tag -d $tag) si elle n'a jamais été publiée."; exit 1; }

out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
SCRIIBE_VERSION="$version" SCRIIBE_APP_SORTIE="$out" tools/faire_app_macos.sh
zip="$out/Scriibe-$version-macos.zip"
ditto -c -k --keepParent "$out/Scriibe.app" "$zip"
# Installateur, sous un nom sans numéro : le lien releases/latest/download/Scriibe-macos.dmg du README reste valable.
dmg="$out/Scriibe-macos.dmg"
tools/faire_dmg_macos.sh "$out/Scriibe.app" "$dmg"

commit="$(git rev-parse --short=7 HEAD)"
echo
echo "── Aperçu ──"
echo "Version   : $version (étiquette $tag)"
echo "Commit    : $commit — $(git log -1 --format=%s)"
echo "Fichiers  : $(basename "$zip") ($(du -h "$zip" | cut -f1)), $(basename "$dmg") ($(du -h "$dmg" | cut -f1))"
echo "Signature : $(codesign -dv "$out/Scriibe.app" 2>&1 | grep -E 'Authority|Signature' | head -n 2 | tr '\n' ' ')"
echo "Dépôt     : $depot — brouillon (invisible tant qu'il n'est pas publié), puis étiquette poussée"
read -r -p "Créer le brouillon et pousser l'étiquette ? (oui/non) " answer
[ "$answer" = "oui" ] || { echo "Annulé : rien n'est créé."; exit 0; }

notes="$(notes_version "$commit")"
gh release create "$tag" "$zip" "$dmg" --repo "$depot" --draft --target "$(git rev-parse HEAD)" --title "Scriibe $version" --notes "$notes"
# Empreintes du zip et du .dmg déposés, relues par signer_manifeste.sh : un fichier Mac remplacé sur GitHub avant la signature est refusé.
signature_dir="$HOME/Library/Application Support/Scriibe-signature"
mkdir -p "$signature_dir/zips-mac" "$signature_dir/dmg-mac" && chmod 700 "$signature_dir"
shasum -a 256 "$zip" | cut -d' ' -f1 > "$signature_dir/zips-mac/${depot//\//_}-$version.sha256"
shasum -a 256 "$dmg" | cut -d' ' -f1 > "$signature_dir/dmg-mac/${depot//\//_}-$version.sha256"
git tag "$tag" HEAD
git push -q "$remote" "refs/tags/$tag"
echo
echo "Brouillon créé et étiquette $tag poussée : les workflows Windows et Linux compilent (≈ 15 min)."
echo "Suivi : gh run list --repo $depot --branch $tag"
echo "Ensuite : tools/signer_manifeste.sh $version${SCRIIBE_DEPOT:+ (avec SCRIIBE_DEPOT=$depot)}"
