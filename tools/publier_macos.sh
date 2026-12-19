#!/bin/bash
# Prépare une version de Scriibe : Scriibe.app signée (« Scribe Dev »), zippée et mise en image disque (Scriibe-macos.dmg), dans une Release GitHub **en brouillon** (invisible des
# Scriibe installés), puis pousse l'étiquette : les workflows Windows et Linux y déposent leurs fichiers attestés. Ensuite
# `tools/signer_manifeste.sh x.y.z` vérifie, signe le manifeste et propose de publier le brouillon.
# Usage : après `cd ui && npm ci && npm run build` et `cargo build --release`, `tools/publier_macos.sh 0.14.0`.
# Dépôt d'essai : `SCRIIBE_DEPOT=scarou/scriibe-essai`, compilation `cargo build --release --features depot-essai`, remote git `essai`.
# Notes de version : en-tête, statut d'essai de chaque système (tools/essais_systemes.txt), puis SCRIIBE_NOTES_FILE s'il est donné ;
# `tools/publier_macos.sh x.y.z --notes-seules` les affiche à blanc, sans rien vérifier ni publier.
# Montre l'aperçu (version, commit, taille, signature) et ne crée le brouillon qu'après un « oui ».
set -euo pipefail
cd "$(dirname "$0")/.."
version="${1:-}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Usage : tools/publier_macos.sh x.y.z [--notes-seules] (par exemple 0.14.0)"; exit 1; }

# Statut d'essai de chaque système, lu dans tools/essais_systemes.txt (une ligne : système, date ou « - », version facultative).
statut_essais() {
  local fichier=tools/essais_systemes.txt nom date ver ligne parties=()
  [ -f "$fichier" ] || { echo "Absent : $fichier" >&2; return 1; }
  for systeme in macos:Mac windows:Windows linux:Linux; do
    nom="${systeme#*:}"
    ligne="$(grep -E "^${systeme%%:*}[[:space:]]" "$fichier" || true)"
    [ -n "$ligne" ] || { echo "Ligne « ${systeme%%:*} » absente de $fichier" >&2; return 1; }
    read -r _ date ver <<<"$ligne"
    if [ "$date" = "-" ]; then
      parties+=("$nom : non essayé")
    elif [[ "$date" =~ ^([0-9]{4})-([0-9]{2})-([0-9]{2})$ ]]; then
      parties+=("$nom : essayé le ${BASH_REMATCH[3]}/${BASH_REMATCH[2]}/${BASH_REMATCH[1]}${ver:+ (version $ver)}")
    else
      echo "Date illisible pour ${systeme%%:*} dans $fichier : $date (attendu AAAA-MM-JJ ou -)" >&2; return 1
    fi
  done
  local texte="" p
  for p in "${parties[@]}"; do texte+="${texte:+ ; }$p"; done
  echo "Essais à la main : $texte."
}

notes_version() {
  local commit="$1" essais
  essais="$(statut_essais)" || return 1
  echo "Scriibe $version (commit $commit). Mac à puce Apple (macOS 14 ou plus récent) : Scriibe-macos.dmg, installation pas à pas dans docs/INSTALLATION_MACOS.md. Windows : Scriibe-windows-setup.exe et Linux : installer-scriibe-linux.sh (guides docs/INSTALLATION_WINDOWS.md et docs/INSTALLATION_LINUX.md). Mise à jour : depuis la fenêtre de Scriibe, onglet « Mise à jour » ; chaque fichier est vérifié par le manifeste signé scriibe-manifest.json."
  echo
  echo "$essais"
  # Notes détaillées (nouveautés, limites) : SCRIIBE_NOTES_FILE=chemin.md, ajoutées après l'en-tête.
  if [ -n "${SCRIIBE_NOTES_FILE:-}" ]; then echo; cat "$SCRIIBE_NOTES_FILE"; fi
}

# À blanc : affiche les notes que le brouillon recevrait, sans rien vérifier, compiler ni publier.
if [ "${2:-}" = "--notes-seules" ]; then
  notes_version "$(git rev-parse --short=7 HEAD)"
  exit $?
fi
statut_essais >/dev/null || exit 1
depot="${SCRIIBE_DEPOT:-scarou/Scriibe}"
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
