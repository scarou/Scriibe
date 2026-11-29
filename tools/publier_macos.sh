#!/bin/bash
# Prépare une version de Scriibe : Scriibe.app signée (« Scribe Dev »), zippée, dans une Release GitHub **en brouillon** (invisible des
# Scriibe installés), puis pousse l'étiquette : les workflows Windows et Linux y déposent leurs fichiers attestés. Ensuite
# `tools/signer_manifeste.sh x.y.z` vérifie, signe le manifeste et propose de publier le brouillon (docs/CADRAGE_MISES_A_JOUR.md § 0).
# Usage : après `cd ui && npm ci && npm run build` et `cargo build --release`, `tools/publier_macos.sh 0.14.0`.
# Dépôt d'essai : `SCRIIBE_DEPOT=scarou/scriibe-essai`, compilation `cargo build --release --features depot-essai`, remote git `essai`.
# Montre l'aperçu (version, commit, taille, signature) et ne crée le brouillon qu'après un « oui ».
set -euo pipefail
cd "$(dirname "$0")/.."
version="${1:-}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Usage : tools/publier_macos.sh x.y.z (par exemple 0.14.0)"; exit 1; }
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
# Toute livraison a un nouveau numéro (docs/CLOTURE.md) : ni Release, ni brouillon, ni étiquette de ce nom.
gh release view "$tag" --repo "$depot" >/dev/null 2>&1 && { echo "La version $tag existe déjà sur $depot (publiée ou en brouillon)."; exit 1; }
[ -z "$(git ls-remote --tags "$remote" "refs/tags/$tag")" ] || { echo "L'étiquette $tag existe déjà sur $depot."; exit 1; }
git rev-parse -q --verify "refs/tags/$tag" >/dev/null && { echo "L'étiquette $tag existe déjà ici : supprime-la (git tag -d $tag) si elle n'a jamais été publiée."; exit 1; }

out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
SCRIIBE_VERSION="$version" SCRIIBE_APP_SORTIE="$out" tools/faire_app_macos.sh
zip="$out/Scriibe-$version-macos.zip"
ditto -c -k --keepParent "$out/Scriibe.app" "$zip"

commit="$(git rev-parse --short=7 HEAD)"
echo
echo "── Aperçu ──"
echo "Version   : $version (étiquette $tag)"
echo "Commit    : $commit — $(git log -1 --format=%s)"
echo "Fichier   : $(basename "$zip") ($(du -h "$zip" | cut -f1))"
echo "Signature : $(codesign -dv "$out/Scriibe.app" 2>&1 | grep -E 'Authority|Signature' | head -n 2 | tr '\n' ' ')"
echo "Dépôt     : $depot — brouillon (invisible tant qu'il n'est pas publié), puis étiquette poussée"
read -r -p "Créer le brouillon et pousser l'étiquette ? (oui/non) " answer
[ "$answer" = "oui" ] || { echo "Annulé : rien n'est créé."; exit 0; }

notes="Scriibe $version (commit $commit). Mac à puce Apple (macOS 14 ou plus récent) : Scriibe-$version-macos.zip, installation pas à pas dans docs/INSTALLATION_MACOS.md. Windows : scriibe-windows-x64.zip et Linux : scriibe-linux-x64.zip (guides docs/INSTALLATION_WINDOWS.md et docs/INSTALLATION_LINUX.md). Mise à jour : depuis la fenêtre de Scriibe, onglet « Mise à jour » ; chaque fichier est vérifié par le manifeste signé scriibe-manifest.json."
# Notes détaillées (nouveautés, essais par système, limites) : SCRIIBE_NOTES_FILE=chemin.md, ajoutées après l'en-tête.
[ -n "${SCRIIBE_NOTES_FILE:-}" ] && notes="$notes"$'\n\n'"$(cat "$SCRIIBE_NOTES_FILE")"
gh release create "$tag" "$zip" --repo "$depot" --draft --target "$(git rev-parse HEAD)" --title "Scriibe $version" --notes "$notes"
# Empreinte du zip déposé, relue par signer_manifeste.sh : un zip Mac remplacé sur GitHub avant la signature est refusé.
signature_dir="$HOME/Library/Application Support/Scriibe-signature"
mkdir -p "$signature_dir/zips-mac" && chmod 700 "$signature_dir"
shasum -a 256 "$zip" | cut -d' ' -f1 > "$signature_dir/zips-mac/${depot//\//_}-$version.sha256"
git tag "$tag" HEAD
git push -q "$remote" "refs/tags/$tag"
echo
echo "Brouillon créé et étiquette $tag poussée : les workflows Windows et Linux compilent (≈ 15 min)."
echo "Suivi : gh run list --repo $depot --branch $tag"
echo "Ensuite : tools/signer_manifeste.sh $version${SCRIIBE_DEPOT:+ (avec SCRIIBE_DEPOT=$depot)}"
